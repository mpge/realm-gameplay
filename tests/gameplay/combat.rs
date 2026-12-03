use super::*;
use std::time::Duration;

#[test]
fn health_clamps_overkill_and_healing() {
    let mut hp = Health::new(25);
    assert_eq!((hp.current(), hp.max()), (25, 25));
    assert!(hp.is_alive());
    assert_eq!(hp.take_damage(Damage(5)), 5);
    assert_eq!(hp.current(), 20);
    assert_eq!(hp.take_damage(Damage(u32::MAX)), 20);
    assert!(!hp.is_alive());
    assert_eq!(hp.take_damage(Damage(1)), 0);
    assert_eq!(hp.heal(u32::MAX), 25);
    assert_eq!(hp.heal(1), 0);
    assert_eq!(Health::new(0).heal(1), 0);
}

#[test]
fn attack_respects_accuracy_and_inclusive_damage_bounds() {
    let attacker = CombatStats {
        attack: 4,
        defence: 99,
        max_hit: 7,
    };
    let defender = CombatStats {
        defence: 6,
        ..CombatStats::default()
    };
    for (roll, damage) in [(0, 1), (6, 7)] {
        let mut draws = [(0..10, 3), (0..7, roll)].into_iter();
        let hit = resolve_attack(&attacker, &defender, |range| {
            let (expected, value) = draws.next().unwrap();
            assert_eq!(range, expected);
            value
        });
        assert_eq!(hit, Damage(damage));
        assert!(draws.next().is_none());
    }
    assert_eq!(
        resolve_attack(&attacker, &defender, |range| {
            assert_eq!(range, 0..10);
            4
        }),
        Damage(0)
    );
}

#[test]
fn zero_and_maximum_combat_ratings_are_well_defined() {
    let zero = CombatStats::default();
    let peak = CombatStats {
        attack: u32::MAX,
        defence: u32::MAX,
        max_hit: u32::MAX,
    };
    assert_eq!(
        resolve_attack(&CombatStats { max_hit: 1, ..zero }, &peak, no_draw),
        Damage(0)
    );
    assert_eq!(
        resolve_attack(&CombatStats { max_hit: 0, ..peak }, &zero, no_draw),
        Damage(0)
    );
    assert_eq!(
        resolve_attack(&peak, &zero, |range| range.end - 1),
        Damage(u32::MAX)
    );
    assert_eq!(
        resolve_attack(&peak, &peak, |range| {
            assert_eq!(range.end, 2 * u64::from(u32::MAX));
            range.end - 1
        }),
        Damage(0)
    );
}

#[test]
fn npc_builder_records_spawn_stats_and_delay() {
    let delay = Duration::from_secs(30);
    let npc = NpcDefinition::new("Goblin")
        .health(25)
        .attack(4)
        .level(5)
        .respawn_after(delay);
    assert_eq!(npc.name, "Goblin");
    assert_eq!((npc.health, npc.attack, npc.level), (25, 4, 5));
    assert_eq!(npc.respawn_after, Some(delay));
    assert_eq!(NpcDefinition::new("Visitor").respawn_after, None);
}

#[test]
fn every_ticket_selects_the_expected_weighted_drop() {
    let (_, sword, reed) = catalog();
    let mut loot = LootTable::default();
    assert_eq!(loot.roll(no_draw), None);
    let entries = [stack(sword, 1), stack(reed, 2), stack(reed, 4)];
    for (&entry, weight) in entries.iter().zip([2, 3, 1]) {
        loot.add(entry, weight).unwrap();
    }
    for (ticket, index) in [0, 0, 1, 1, 1, 2].into_iter().enumerate() {
        assert_eq!(
            loot.roll(|range| {
                assert_eq!(range, 0..6);
                ticket as u64
            }),
            Some(entries[index])
        );
    }
}

#[test]
fn loot_rejects_invalid_entries_and_keeps_previous_weights() {
    let (_, sword, _) = catalog();
    let mut loot = LootTable::default();
    loot.add(stack(sword, 1), u64::MAX).unwrap();
    let before = loot.clone();
    assert_eq!(loot.add(stack(sword, 0), 1), Err(LootError::EmptyStack));
    assert_eq!(loot.add(stack(sword, 1), 0), Err(LootError::ZeroWeight));
    assert_eq!(loot.add(stack(sword, 1), 1), Err(LootError::WeightOverflow));
    assert_eq!(loot, before);
    assert_eq!(loot.roll(|range| range.end - 1), Some(stack(sword, 1)));
}
