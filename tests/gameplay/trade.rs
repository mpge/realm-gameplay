use super::*;
use Party::{First, Second};

fn accept_both(trade: &mut Trade) {
    let revision = trade.revision();
    trade.accept(First, revision).unwrap();
    trade.accept(Second, revision).unwrap();
}

#[test]
fn changes_and_withdrawals_clear_both_acceptances_and_reject_stale_revisions() {
    let (items, sword, reed) = catalog();
    let mut trade = Trade::new();
    trade.set_offer(First, reed, 2, &items).unwrap();
    trade.set_offer(Second, sword, 1, &items).unwrap();
    let original = trade.revision();
    accept_both(&mut trade);
    trade.set_offer(First, reed, 3, &items).unwrap();
    assert_eq!(trade.offer(First), &[stack(reed, 3)]);
    assert_eq!(trade.offer(Second), &[stack(sword, 1)]);
    assert!(!trade.accepted(First));
    assert!(!trade.accepted(Second));
    assert_eq!(
        trade.accept(Second, original),
        Err(TradeError::StaleRevision)
    );
    assert_eq!(trade.revision(), original + 1);
    accept_both(&mut trade);
    trade.set_offer(Second, sword, 0, &items).unwrap();
    assert!(trade.offer(Second).is_empty());
    assert!(!trade.accepted(First));
    assert!(!trade.accepted(Second));
}

#[test]
fn invalid_or_identical_offers_preserve_the_displayed_revision() {
    struct Keepsake;
    impl Item for Keepsake {
        fn definition() -> ItemDefinition {
            ItemDefinition::new("Keepsake").tradeable(false)
        }
    }
    let (mut items, _, reed) = catalog();
    let bound = items.register::<Keepsake>().unwrap();
    let mut trade = Trade::new();
    trade.set_offer(First, reed, 1, &items).unwrap();
    let revision = trade.revision();
    accept_both(&mut trade);
    trade.set_offer(First, reed, 1, &items).unwrap();
    trade.set_offer(Second, bound, 0, &items).unwrap();
    assert_eq!(
        trade.set_offer(Second, bound, 1, &items),
        Err(TradeError::BoundItem(bound))
    );
    let missing = ItemId(0);
    assert_eq!(
        trade.set_offer(Second, missing, 1, &items),
        Err(TradeError::Inventory(InventoryError::UnknownItem(missing)))
    );
    assert_eq!(trade.revision(), revision);
    assert!(trade.accepted(First) && trade.accepted(Second));
    assert!(trade.offer(Second).is_empty());
}

#[test]
fn full_inventories_can_swap_after_distinct_acceptances_exactly_once() {
    let (items, sword, reed) = catalog();
    let (mut first, mut second) = (Inventory::new(1), Inventory::new(1));
    first.add(sword, 1, &items).unwrap();
    second.add(reed, 4, &items).unwrap();
    let mut trade = Trade::new();
    trade.set_offer(First, sword, 1, &items).unwrap();
    trade.set_offer(Second, reed, 4, &items).unwrap();
    let revision = trade.revision();
    trade.accept(First, revision).unwrap();
    trade.accept(First, revision).unwrap();
    assert_eq!(
        trade.complete(&mut first, &mut second, &items),
        Err(TradeError::AwaitingAcceptance)
    );
    trade.accept(Second, revision).unwrap();
    trade.complete(&mut first, &mut second, &items).unwrap();
    assert!(trade.is_complete());
    assert_eq!(
        trade.complete(&mut first, &mut second, &items),
        Err(TradeError::Completed)
    );
    assert_eq!(trade.accept(First, revision), Err(TradeError::Completed));
    assert_eq!(
        trade.set_offer(First, sword, 0, &items),
        Err(TradeError::Completed)
    );
    assert_eq!(first.slots(), &[Some(stack(reed, 4))]);
    assert_eq!(second.slots(), &[Some(stack(sword, 1))]);
}

#[test]
fn late_space_failure_rolls_back_both_offers_and_can_be_retried() {
    let (items, sword, reed) = catalog();
    let (mut first, mut second) = (Inventory::new(2), Inventory::new(2));
    first.add(reed, 5, &items).unwrap();
    second.add(sword, 2, &items).unwrap();
    let mut trade = Trade::new();
    trade.set_offer(First, reed, 2, &items).unwrap();
    trade.set_offer(Second, sword, 2, &items).unwrap();
    accept_both(&mut trade);
    let before = (first.clone(), second.clone());
    assert_eq!(
        trade.complete(&mut first, &mut second, &items),
        Err(TradeError::Inventory(InventoryError::NoSpace))
    );
    assert_eq!((&first, &second), (&before.0, &before.1));
    assert!(!trade.is_complete());
    first.remove(reed, 3).unwrap();
    trade.complete(&mut first, &mut second, &items).unwrap();
    assert_eq!((first.count(sword), second.count(reed)), (2, 2));
}

#[test]
fn settlement_rechecks_every_offered_item_after_acceptance() {
    let (items, sword, reed) = catalog();
    let (mut first, mut second) = (Inventory::new(3), Inventory::new(2));
    first.add(sword, 1, &items).unwrap();
    first.add(reed, 3, &items).unwrap();
    let mut trade = Trade::new();
    trade.set_offer(First, sword, 1, &items).unwrap();
    trade.set_offer(First, reed, 3, &items).unwrap();
    accept_both(&mut trade);
    first.remove(reed, 1).unwrap();
    let before = (first.clone(), second.clone());
    assert_eq!(
        trade.complete(&mut first, &mut second, &items),
        Err(TradeError::Inventory(InventoryError::InsufficientItems))
    );
    assert_eq!((first, second), before);
    assert!(!trade.is_complete());
}
