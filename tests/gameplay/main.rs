//! Exercises the public API as a standalone game's rules would use it.

use realm_gameplay::*;

mod combat;
mod inventory;
mod progression;
mod trade;

struct IronSword;
impl Item for IronSword {
    fn definition() -> ItemDefinition {
        ItemDefinition::new("Iron Sword")
            .attack(12)
            .value(150)
            .tradeable(true)
            .stackable(false)
            .equip_in(EquipmentSlot::MainHand)
    }
}

struct Reed;
impl Item for Reed {
    fn definition() -> ItemDefinition {
        ItemDefinition::new("Reed").tradeable(true).stackable(true)
    }
}

fn catalog() -> (ItemRegistry, ItemId, ItemId) {
    let mut items = ItemRegistry::default();
    let sword = items.register::<IronSword>().unwrap();
    let reed = items.register::<Reed>().unwrap();
    (items, sword, reed)
}

fn stack(item: ItemId, quantity: u32) -> ItemStack {
    ItemStack { item, quantity }
}

fn no_draw(_: std::ops::Range<u64>) -> u64 {
    panic!("unexpected random draw")
}
