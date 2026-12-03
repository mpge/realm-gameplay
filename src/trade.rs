use crate::{Inventory, InventoryError, ItemId, ItemRegistry, ItemStack};
use std::fmt;

/// The two inventory owners in a trade, in completion argument order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Party {
    /// Owner of the first inventory.
    First,
    /// Owner of the second inventory.
    Second,
}

impl Party {
    fn index(self) -> usize {
        match self {
            Self::First => 0,
            Self::Second => 1,
        }
    }
}

/// A proposed change, acceptance, or settlement could not be applied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TradeError {
    /// The trade has already settled.
    Completed,
    /// Acceptance referred to an older or unknown revision.
    StaleRevision,
    /// One or both parties have yet to accept the current revision.
    AwaitingAcceptance,
    /// The registered item cannot be traded.
    BoundItem(ItemId),
    /// The inventory rules rejected a proposed item or exchange.
    Inventory(InventoryError),
    /// A fresh revision cannot be issued.
    RevisionOverflow,
}

impl fmt::Display for TradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Completed => f.write_str("trade already completed"),
            Self::StaleRevision => f.write_str("offer revision has changed"),
            Self::AwaitingAcceptance => {
                f.write_str("both parties must accept the current revision")
            }
            Self::BoundItem(item) => write!(f, "item {:#018x} cannot be traded", item.0),
            Self::Inventory(error) => error.fmt(f),
            Self::RevisionOverflow => f.write_str("trade revision limit reached"),
        }
    }
}

impl std::error::Error for TradeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Inventory(error) => Some(error),
            _ => None,
        }
    }
}

fn check_tradeable(item: ItemId, items: &ItemRegistry) -> Result<(), TradeError> {
    match items.get(item) {
        None => Err(TradeError::Inventory(InventoryError::UnknownItem(item))),
        Some(def) if !def.tradeable => Err(TradeError::BoundItem(item)),
        Some(_) => Ok(()),
    }
}

/// A two-party offer with revision-bound acceptance. Offers do not reserve items.
/// The caller associates each [`Party`] with the same owner throughout the trade.
#[derive(Debug, Default)]
pub struct Trade {
    offers: [Vec<ItemStack>; 2],
    revision: u64,
    accepted: [bool; 2],
    completed: bool,
}

impl Trade {
    /// Opens a trade with empty offers at revision zero.
    pub fn new() -> Self {
        Self::default()
    }
    /// Returns the revision for both parties' combined offers.
    pub fn revision(&self) -> u64 {
        self.revision
    }
    /// Reads the items and quantities currently offered by a party.
    pub fn offer(&self, party: Party) -> &[ItemStack] {
        &self.offers[party.index()]
    }
    /// Whether the party has accepted the current revision.
    pub fn accepted(&self, party: Party) -> bool {
        self.accepted[party.index()]
    }
    /// Whether the exchange has already been applied.
    pub fn is_complete(&self) -> bool {
        self.completed
    }

    /// Sets one item's absolute offered quantity. Zero withdraws the item.
    /// A real change advances the revision and clears both acceptances.
    pub fn set_offer(
        &mut self,
        party: Party,
        item: ItemId,
        quantity: u32,
        items: &ItemRegistry,
    ) -> Result<(), TradeError> {
        if self.completed {
            return Err(TradeError::Completed);
        }
        if quantity > 0 {
            check_tradeable(item, items)?;
        }
        let offer = &mut self.offers[party.index()];
        let index = offer.iter().position(|s| s.item == item);
        if index.map_or(0, |i| offer[i].quantity) == quantity {
            return Ok(());
        }
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(TradeError::RevisionOverflow)?;
        match index {
            Some(i) if quantity == 0 => {
                offer.remove(i);
            }
            Some(i) => offer[i].quantity = quantity,
            None => offer.push(ItemStack { item, quantity }),
        }
        self.revision = next_revision;
        self.accepted = [false; 2];
        Ok(())
    }

    /// Accepts exactly the displayed revision. Duplicate acceptance is harmless.
    pub fn accept(&mut self, party: Party, revision: u64) -> Result<(), TradeError> {
        if self.completed {
            return Err(TradeError::Completed);
        }
        if revision != self.revision {
            return Err(TradeError::StaleRevision);
        }
        self.accepted[party.index()] = true;
        Ok(())
    }

    /// Settles a mutually accepted revision exactly once. Both outgoing offers
    /// free their slots before incoming items are placed. On failure the offers,
    /// acceptances, and inventories remain available for a retry.
    pub fn complete(
        &mut self,
        first: &mut Inventory,
        second: &mut Inventory,
        items: &ItemRegistry,
    ) -> Result<(), TradeError> {
        if self.completed {
            return Err(TradeError::Completed);
        }
        if self.accepted != [true; 2] {
            return Err(TradeError::AwaitingAcceptance);
        }
        for stack in self.offers.iter().flatten() {
            check_tradeable(stack.item, items)?;
        }
        first
            .exchange(second, &self.offers[0], &self.offers[1], items)
            .map_err(TradeError::Inventory)?;
        self.completed = true;
        Ok(())
    }
}
