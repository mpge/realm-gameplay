use crate::{EquipmentSlot, ItemId, ItemRegistry, ItemStack};
use std::{collections::BTreeMap, fmt};

/// A rejected inventory or equipment operation. Both containers retain their contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InventoryError {
    /// No definition exists for this item.
    UnknownItem(ItemId),
    /// The requested units are absent.
    InsufficientItems,
    /// The inventory cannot fit the entire addition.
    NoSpace,
    /// This item has no equipment slot.
    NotEquippable,
    /// There is no item in the requested equipment slot.
    EmptyEquipmentSlot,
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(id) => write!(f, "unknown item {:#018x}", id.0),
            Self::InsufficientItems => f.write_str("insufficient items"),
            Self::NoSpace => f.write_str("insufficient inventory space"),
            Self::NotEquippable => f.write_str("item has no equipment slot"),
            Self::EmptyEquipmentSlot => f.write_str("equipment slot is empty"),
        }
    }
}

impl std::error::Error for InventoryError {}

/// Fixed slots with stable positions. A stack holds up to [`u32::MAX`] units.
/// Removing an item leaves its slot available for the next addition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Inventory {
    slots: Vec<Option<ItemStack>>,
}

impl Inventory {
    /// Creates an empty inventory with the specified number of slots.
    pub fn new(capacity: usize) -> Self {
        Self {
            slots: vec![None; capacity],
        }
    }

    /// Returns occupied and empty slots in display order.
    pub fn slots(&self) -> &[Option<ItemStack>] {
        &self.slots
    }

    /// Counts all units across slots.
    pub fn count(&self, item: ItemId) -> u64 {
        self.slots
            .iter()
            .flatten()
            .filter(|s| s.item == item)
            .map(|s| u64::from(s.quantity))
            .sum()
    }

    /// Returns whether at least `quantity` units are present.
    pub fn has(&self, item: ItemId, quantity: u32) -> bool {
        self.count(item) >= u64::from(quantity)
    }

    /// Adds all units or leaves every slot untouched. Existing stacks fill first,
    /// then empty slots in order. A zero quantity is a no-op.
    pub fn add(
        &mut self,
        item: ItemId,
        quantity: u32,
        items: &ItemRegistry,
    ) -> Result<(), InventoryError> {
        if quantity == 0 {
            return Ok(());
        }
        let stackable = items
            .get(item)
            .ok_or(InventoryError::UnknownItem(item))?
            .stackable;
        let limit = if stackable { u32::MAX } else { 1 };
        let mut needed = quantity;
        for slot in &self.slots {
            let available = match slot {
                None => limit,
                Some(stack) if stackable && stack.item == item => limit - stack.quantity,
                _ => 0,
            };
            needed = needed.saturating_sub(available);
            if needed == 0 {
                break;
            }
        }
        if needed != 0 {
            return Err(InventoryError::NoSpace);
        }

        let mut left = quantity;
        if stackable {
            for stack in self.slots.iter_mut().flatten().filter(|s| s.item == item) {
                let added = left.min(limit - stack.quantity);
                stack.quantity += added;
                left -= added;
                if left == 0 {
                    return Ok(());
                }
            }
        }
        for slot in self.slots.iter_mut().filter(|s| s.is_none()) {
            let added = left.min(limit);
            *slot = Some(ItemStack {
                item,
                quantity: added,
            });
            left -= added;
            if left == 0 {
                break;
            }
        }
        Ok(())
    }

    /// Removes the entire quantity in slot order, or leaves the inventory untouched.
    pub fn remove(&mut self, item: ItemId, quantity: u32) -> Result<(), InventoryError> {
        if !self.has(item, quantity) {
            return Err(InventoryError::InsufficientItems);
        }
        let mut left = quantity;
        for slot in &mut self.slots {
            if left == 0 {
                break;
            }
            if let Some(stack) = slot
                && stack.item == item
            {
                let taken = left.min(stack.quantity);
                stack.quantity -= taken;
                left -= taken;
                if stack.quantity == 0 {
                    *slot = None;
                }
            }
        }
        Ok(())
    }

    /// Moves all requested units to the destination atomically. Storage transfers
    /// allow bound items. Player-to-player trade restrictions apply in [`crate::Trade`].
    pub fn transfer(
        &mut self,
        to: &mut Self,
        item: ItemId,
        quantity: u32,
        items: &ItemRegistry,
    ) -> Result<(), InventoryError> {
        self.exchange(to, &[ItemStack { item, quantity }], &[], items)
    }

    pub(crate) fn exchange(
        &mut self,
        other: &mut Self,
        outgoing: &[ItemStack],
        incoming: &[ItemStack],
        items: &ItemRegistry,
    ) -> Result<(), InventoryError> {
        let (mut first, mut second) = (self.clone(), other.clone());
        for stack in outgoing {
            first.remove(stack.item, stack.quantity)?;
        }
        for stack in incoming {
            second.remove(stack.item, stack.quantity)?;
        }
        for stack in outgoing {
            second.add(stack.item, stack.quantity, items)?;
        }
        for stack in incoming {
            first.add(stack.item, stack.quantity, items)?;
        }
        *self = first;
        *other = second;
        Ok(())
    }
}

/// Worn items, limited to one unit per equipment slot.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Equipment {
    worn: BTreeMap<EquipmentSlot, ItemId>,
}

impl Equipment {
    /// Looks up the item worn in a slot.
    pub fn get(&self, slot: EquipmentSlot) -> Option<ItemId> {
        self.worn.get(&slot).copied()
    }

    /// Equips one unit from the pack. A replaced item returns to the pack as part of the same operation.
    pub fn equip(
        &mut self,
        item: ItemId,
        pack: &mut Inventory,
        items: &ItemRegistry,
    ) -> Result<(), InventoryError> {
        let slot = items
            .get(item)
            .ok_or(InventoryError::UnknownItem(item))?
            .equipment_slot
            .ok_or(InventoryError::NotEquippable)?;
        let mut next = pack.clone();
        next.remove(item, 1)?;
        if let Some(old) = self.get(slot) {
            next.add(old, 1, items)?;
        }
        *pack = next;
        self.worn.insert(slot, item);
        Ok(())
    }

    /// Moves the worn item to the pack if it fits.
    pub fn unequip(
        &mut self,
        slot: EquipmentSlot,
        pack: &mut Inventory,
        items: &ItemRegistry,
    ) -> Result<(), InventoryError> {
        let item = self.get(slot).ok_or(InventoryError::EmptyEquipmentSlot)?;
        pack.add(item, 1, items)?;
        self.worn.remove(&slot);
        Ok(())
    }
}
