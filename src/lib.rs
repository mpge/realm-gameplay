//! Gameplay rules for a caller-owned game loop. Inventories and trades use a shared
//! [`ItemRegistry`]. The caller supplies simulation time and bounded random draws.
//!
//! ```
//! use realm_gameplay::{Inventory, Item, ItemDefinition, ItemRegistry};
//!
//! struct Acorn;
//! impl Item for Acorn {
//!     fn definition() -> ItemDefinition {
//!         ItemDefinition::new("Acorn").stackable(true)
//!     }
//! }
//! let mut items = ItemRegistry::default();
//! let acorn = items.register::<Acorn>()?;
//! let mut pack = Inventory::new(1);
//! let mut chest = Inventory::new(1);
//! pack.add(acorn, 12, &items)?;
//! pack.transfer(&mut chest, acorn, 5, &items)?;
//! assert_eq!((pack.count(acorn), chest.count(acorn)), (7, 5));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Not yet
//!
//! ECS adapters, world-distance checks, and persistence belong to the engine
//! integration. This crate operates on the gameplay data supplied by the caller.

mod combat;
mod gathering;
mod inventory;
mod items;
mod skills;
mod trade;

pub use combat::{
    CombatStats, Damage, Health, LootError, LootTable, NpcDefinition, resolve_attack,
};
pub use gathering::{
    GatherError, GatherOutcome, ResourceError, ResourceNode, ResourceNodeDefinition, gather,
};
pub use inventory::{Equipment, Inventory, InventoryError};
pub use items::{
    EquipmentSlot, Item, ItemDefinition, ItemId, ItemIdConflict, ItemRegistry, ItemStack,
};
pub use skills::{LevelUp, MAX_LEVEL, Skill, Skills, xp_for_level};
pub use trade::{Party, Trade, TradeError};

use std::ops::Range;

fn draw(rng: &mut impl FnMut(Range<u64>) -> u64, end: u64) -> u64 {
    let value = rng(0..end);
    assert!(value < end, "random draw {value} outside 0..{end}");
    value
}
