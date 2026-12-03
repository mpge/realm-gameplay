use std::{
    any::{TypeId, type_name},
    collections::{HashMap, hash_map::Entry},
    fmt,
};

/// A game-defined item type and its shared properties.
pub trait Item: 'static {
    /// Builds the definition used by all instances of this item.
    fn definition() -> ItemDefinition;

    /// Identity key, defaulting to the fully qualified Rust type name. Override
    /// with a permanent key when IDs must survive renames or compiler changes.
    fn key() -> &'static str {
        type_name::<Self>()
    }
}

/// The 64-bit FNV-1a hash of the UTF-8 bytes of [`Item::key`]. Independent of
/// registration order, machine endianness, and the item's display name.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ItemId(pub u64);

impl ItemId {
    /// Computes the same ID used when registering `T`.
    pub fn of<T: Item>() -> Self {
        Self(T::key().bytes().fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        }))
    }
}

/// A location that holds one piece of equipment.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum EquipmentSlot {
    /// Headgear.
    Head,
    /// Torso clothing or armour.
    Body,
    /// Main-hand weapon or tool.
    MainHand,
    /// Off-hand item such as a shield.
    OffHand,
    /// Footwear.
    Feet,
}

/// Properties shared by every unit of an item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemDefinition {
    /// Player-facing name.
    pub name: String,
    /// Attack bonus when used by the game.
    pub attack: u32,
    /// Value in game-defined currency units.
    pub value: u32,
    /// Whether this item may be offered in a [`crate::Trade`].
    pub tradeable: bool,
    /// Whether multiple units may occupy one inventory slot.
    pub stackable: bool,
    /// Equipment destination, if wearable.
    pub equipment_slot: Option<EquipmentSlot>,
}

impl ItemDefinition {
    /// Creates an unequippable, non-stackable, non-tradeable item with zero attack and value.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            attack: 0,
            value: 0,
            tradeable: false,
            stackable: false,
            equipment_slot: None,
        }
    }

    /// Sets the attack bonus.
    pub fn attack(mut self, attack: u32) -> Self {
        self.attack = attack;
        self
    }
    /// Sets the currency value.
    pub fn value(mut self, value: u32) -> Self {
        self.value = value;
        self
    }
    /// Sets whether player trades can include the item.
    pub fn tradeable(mut self, tradeable: bool) -> Self {
        self.tradeable = tradeable;
        self
    }
    /// Sets whether units can share a slot.
    pub fn stackable(mut self, stackable: bool) -> Self {
        self.stackable = stackable;
        self
    }
    /// Allows one unit to be equipped in this slot.
    pub fn equip_in(mut self, slot: EquipmentSlot) -> Self {
        self.equipment_slot = Some(slot);
        self
    }
}

/// An item and its unit count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemStack {
    /// The registered item identity.
    pub item: ItemId,
    /// Number of units.
    pub quantity: u32,
}

/// Another item type has already claimed this ID in the registry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemIdConflict(pub ItemId);

impl fmt::Display for ItemIdConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "another item type is registered with ID {:#018x}",
            self.0.0
        )
    }
}

impl std::error::Error for ItemIdConflict {}

/// Catalog of definitions shared by inventories, equipment, nodes, and trades.
#[derive(Debug, Default)]
pub struct ItemRegistry {
    entries: HashMap<ItemId, (TypeId, ItemDefinition)>,
}

impl ItemRegistry {
    /// Registers a type once. Re-registering the same type returns its original ID.
    pub fn register<T: Item>(&mut self) -> Result<ItemId, ItemIdConflict> {
        let id = ItemId::of::<T>();
        match self.entries.entry(id) {
            Entry::Occupied(entry) if entry.get().0 != TypeId::of::<T>() => Err(ItemIdConflict(id)),
            Entry::Occupied(_) => Ok(id),
            Entry::Vacant(entry) => {
                entry.insert((TypeId::of::<T>(), T::definition()));
                Ok(id)
            }
        }
    }

    /// Looks up a registered definition by ID.
    pub fn get(&self, id: ItemId) -> Option<&ItemDefinition> {
        self.entries.get(&id).map(|(_, definition)| definition)
    }
}
