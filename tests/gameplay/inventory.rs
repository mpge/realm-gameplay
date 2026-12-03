use super::*;

#[test]
fn definitions_and_ids_survive_reregistration_and_registration_order() {
    let (items, sword, reed) = catalog();
    let def = items.get(sword).unwrap();
    assert_eq!(def.name, "Iron Sword");
    assert_eq!((def.attack, def.value), (12, 150));
    assert!(def.tradeable);
    assert!(!def.stackable);
    assert_eq!(def.equipment_slot, Some(EquipmentSlot::MainHand));
    assert_ne!(sword, reed);
    assert_eq!(IronSword::key(), std::any::type_name::<IronSword>());
    assert_eq!(sword, ItemId::of::<IronSword>());
    let mut reversed = ItemRegistry::default();
    assert_eq!(reversed.register::<Reed>(), Ok(reed));
    assert_eq!(reversed.register::<IronSword>(), Ok(sword));
    assert_eq!(reversed.register::<IronSword>(), Ok(sword));
}

#[test]
fn permanent_key_has_reproducible_hash_and_conflicts_preserve_original() {
    struct First;
    impl Item for First {
        fn key() -> &'static str {
            "a"
        }
        fn definition() -> ItemDefinition {
            ItemDefinition::new("First")
        }
    }
    struct Second;
    impl Item for Second {
        fn key() -> &'static str {
            "a"
        }
        fn definition() -> ItemDefinition {
            ItemDefinition::new("Second")
        }
    }
    let mut items = ItemRegistry::default();
    let id = items.register::<First>().unwrap();
    assert_eq!(id, ItemId(0xaf63dc4c8601ec8c));
    assert_eq!(items.register::<Second>(), Err(ItemIdConflict(id)));
    assert_eq!(items.get(id).unwrap().name, "First");
}

#[test]
fn existing_stacks_fill_before_holes_and_nonstackables_take_one_slot_each() {
    let (items, sword, reed) = catalog();
    let mut bag = Inventory::new(4);
    bag.add(sword, 1, &items).unwrap();
    bag.add(reed, 4, &items).unwrap();
    bag.remove(sword, 1).unwrap();
    bag.add(reed, 3, &items).unwrap();
    assert_eq!(bag.slots(), &[None, Some(stack(reed, 7)), None, None]);
    bag.add(sword, 3, &items).unwrap();
    assert_eq!(bag.count(sword), 3);
    assert!(bag.has(reed, 7));
    assert!(!bag.has(reed, 8));
    bag.remove(sword, 2).unwrap();
    assert_eq!(
        bag.slots(),
        &[None, Some(stack(reed, 7)), None, Some(stack(sword, 1))]
    );
}

#[test]
fn stack_overflow_spills_and_insufficient_room_preserves_partial_stacks() {
    let (items, _, reed) = catalog();
    let mut bag = Inventory::new(2);
    bag.add(reed, u32::MAX - 2, &items).unwrap();
    bag.add(reed, 5, &items).unwrap();
    assert_eq!(bag.count(reed), u64::from(u32::MAX) + 3);
    let before = bag.clone();
    assert_eq!(
        bag.add(reed, u32::MAX, &items),
        Err(InventoryError::NoSpace)
    );
    assert_eq!(bag, before);
    bag.remove(reed, 4).unwrap();
    bag.remove(reed, u32::MAX - 1).unwrap();
    assert_eq!(bag.slots(), &[None, None]);
}

#[test]
fn rejects_unknown_items_missing_units_and_adds_that_only_partly_fit() {
    let (items, sword, _) = catalog();
    let mut bag = Inventory::new(3);
    bag.add(sword, 2, &items).unwrap();
    let before = bag.clone();
    assert_eq!(
        bag.add(ItemId(0), 1, &items),
        Err(InventoryError::UnknownItem(ItemId(0)))
    );
    assert_eq!(bag.add(sword, 2, &items), Err(InventoryError::NoSpace));
    assert_eq!(bag.remove(sword, 3), Err(InventoryError::InsufficientItems));
    assert_eq!(bag, before);
    let mut empty = Inventory::new(0);
    empty.add(sword, 0, &items).unwrap();
    empty.remove(sword, 0).unwrap();
    assert_eq!(empty.add(sword, 1, &items), Err(InventoryError::NoSpace));
}

#[test]
fn transfer_preserves_both_inventories_on_no_space_or_shortfall() {
    let (items, sword, reed) = catalog();
    let (mut from, mut to) = (Inventory::new(3), Inventory::new(2));
    from.add(sword, 2, &items).unwrap();
    to.add(reed, 3, &items).unwrap();
    let before = (from.clone(), to.clone());
    assert_eq!(
        from.transfer(&mut to, sword, 2, &items),
        Err(InventoryError::NoSpace)
    );
    assert_eq!((&from, &to), (&before.0, &before.1));
    assert_eq!(
        from.transfer(&mut to, sword, 3, &items),
        Err(InventoryError::InsufficientItems)
    );
    assert_eq!((&from, &to), (&before.0, &before.1));
    from.transfer(&mut to, sword, 1, &items).unwrap();
    assert_eq!((from.count(sword), to.count(sword)), (1, 1));
}

#[test]
fn equipping_replaces_one_unit_and_unequipping_requires_space() {
    struct Staff;
    impl Item for Staff {
        fn definition() -> ItemDefinition {
            ItemDefinition::new("Staff")
                .stackable(true)
                .equip_in(EquipmentSlot::MainHand)
        }
    }
    let (mut items, sword, reed) = catalog();
    let staff = items.register::<Staff>().unwrap();
    let mut pack = Inventory::new(1);
    let mut gear = Equipment::default();
    assert_eq!(
        gear.equip(reed, &mut pack, &items),
        Err(InventoryError::NotEquippable)
    );
    assert_eq!(
        gear.equip(sword, &mut pack, &items),
        Err(InventoryError::InsufficientItems)
    );
    pack.add(sword, 1, &items).unwrap();
    gear.equip(sword, &mut pack, &items).unwrap();
    pack.add(staff, 2, &items).unwrap();
    let before = (gear.clone(), pack.clone());
    assert_eq!(
        gear.equip(staff, &mut pack, &items),
        Err(InventoryError::NoSpace)
    );
    assert_eq!((&gear, &pack), (&before.0, &before.1));
    pack.remove(staff, 1).unwrap();
    gear.equip(staff, &mut pack, &items).unwrap();
    assert_eq!(gear.get(EquipmentSlot::MainHand), Some(staff));
    assert_eq!(pack.count(sword), 1);
    assert_eq!(
        gear.unequip(EquipmentSlot::MainHand, &mut pack, &items),
        Err(InventoryError::NoSpace)
    );
    pack.remove(sword, 1).unwrap();
    gear.unequip(EquipmentSlot::MainHand, &mut pack, &items)
        .unwrap();
    assert_eq!(pack.count(staff), 1);
    assert_eq!(gear.get(EquipmentSlot::MainHand), None);
    assert_eq!(
        gear.unequip(EquipmentSlot::MainHand, &mut pack, &items),
        Err(InventoryError::EmptyEquipmentSlot)
    );
}
