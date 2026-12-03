use super::*;
use std::time::Duration;

struct Foraging;
impl Skill for Foraging {
    const NAME: &'static str = "foraging";
}
struct Mining;
impl Skill for Mining {
    const NAME: &'static str = "mining";
}

#[test]
fn every_level_changes_at_its_documented_threshold() {
    let mut skills = Skills::default();
    assert_eq!(skills.level::<Foraging>(), 1);
    assert_eq!(skills.xp::<Foraging>(), 0);
    assert_eq!(xp_for_level(0), 0);
    assert_eq!(xp_for_level(2), 27);
    assert_eq!(xp_for_level(3), 116);
    for level in 2..=MAX_LEVEL {
        let threshold = xp_for_level(level);
        let short = threshold - skills.xp::<Foraging>() - 1;
        assert!(skills.gain::<Foraging>(short).is_empty());
        assert_eq!(skills.level::<Foraging>(), level - 1);
        assert_eq!(
            skills.gain::<Foraging>(1),
            [LevelUp {
                skill: Foraging::NAME,
                level
            }]
        );
        assert_eq!(skills.level::<Foraging>(), level);
    }
    assert_eq!(xp_for_level(100), skills.xp::<Foraging>());
    assert_eq!(skills.level::<Mining>(), 1);
}

#[test]
fn large_awards_report_every_crossing_once_and_cap_at_99() {
    let mut skills = Skills::default();
    assert!(skills.gain::<Mining>(0).is_empty());
    skills.gain::<Mining>(1);
    let levels = skills.gain::<Mining>(u64::MAX);
    let expected: Vec<_> = (2..=99)
        .map(|level| LevelUp {
            skill: Mining::NAME,
            level,
        })
        .collect();
    assert_eq!(levels, expected);
    assert_eq!(skills.xp::<Mining>(), xp_for_level(99));
    assert!(skills.gain::<Mining>(u64::MAX).is_empty());
}

#[test]
fn invalid_node_definitions_are_rejected() {
    let build = |level, qty, chance| {
        ResourceNodeDefinition::new::<Foraging>(
            level,
            stack(ItemId(1), qty),
            10,
            chance,
            Duration::ZERO,
        )
    };
    assert_eq!(build(0, 1, 0), Err(ResourceError::InvalidLevel));
    assert_eq!(build(100, 1, 0), Err(ResourceError::InvalidLevel));
    assert_eq!(build(99, 0, 0), Err(ResourceError::EmptyYield));
    assert_eq!(build(99, 1, 101), Err(ResourceError::InvalidChance));
}

#[test]
fn failed_gathers_preserve_inventory_xp_and_node_without_drawing() {
    let (items, sword, reed) = catalog();
    let def =
        ResourceNodeDefinition::new::<Foraging>(2, stack(reed, 1), 30, 50, Duration::ZERO).unwrap();
    let mut node = ResourceNode::new(def);
    let mut bag = Inventory::new(1);
    bag.add(sword, 1, &items).unwrap();
    let mut skills = Skills::default();
    skills.gain::<Mining>(xp_for_level(5));
    assert_eq!(
        gather(
            &mut node,
            Duration::ZERO,
            &mut skills,
            &mut bag,
            &items,
            no_draw
        ),
        Err(GatherError::LevelTooLow)
    );
    assert_eq!(skills.xp::<Foraging>(), 0);
    skills.gain::<Foraging>(xp_for_level(2));
    let before = (bag.clone(), skills.clone(), node.clone());
    assert_eq!(
        gather(
            &mut node,
            Duration::ZERO,
            &mut skills,
            &mut bag,
            &items,
            no_draw
        ),
        Err(GatherError::Inventory(InventoryError::NoSpace))
    );
    assert_eq!((bag, skills, node), before);
}

#[test]
fn gathering_awards_items_and_levels_and_respawns_at_the_deadline() {
    let (items, _, reed) = catalog();
    let delay = Duration::from_secs(10);
    let at = Duration::from_secs(5);
    let def = ResourceNodeDefinition::new::<Foraging>(1, stack(reed, 2), 100, 40, delay).unwrap();
    let mut node = ResourceNode::new(def);
    let other = ResourceNode::new(def);
    assert_eq!(node.definition().requirement(), (Foraging::NAME, 1));
    assert_eq!(def.yield_stack(), stack(reed, 2));
    assert_eq!(
        (def.xp(), def.depletion_percent(), def.respawn_after()),
        (100, 40, delay)
    );
    let (mut bag, mut skills) = (Inventory::new(1), Skills::default());
    let result = gather(&mut node, at, &mut skills, &mut bag, &items, |range| {
        assert_eq!(range, 0..100);
        39
    })
    .unwrap();
    assert!(result.depleted);
    assert_eq!(result.received, stack(reed, 2));
    assert_eq!(
        result.level_ups,
        [LevelUp {
            skill: Foraging::NAME,
            level: 2
        }]
    );
    assert!(other.is_available(at));
    let just_before = at + delay - Duration::from_nanos(1);
    assert_eq!(
        gather(
            &mut node,
            just_before,
            &mut skills,
            &mut bag,
            &items,
            no_draw
        ),
        Err(GatherError::Depleted)
    );
    assert_eq!((skills.xp::<Foraging>(), bag.count(reed)), (100, 2));
    let result = gather(&mut node, at + delay, &mut skills, &mut bag, &items, |_| 40).unwrap();
    assert!(!result.depleted);
    assert!(node.is_available(at + delay));
    assert_eq!((skills.xp::<Foraging>(), bag.count(reed)), (200, 4));
}

#[test]
fn deterministic_chances_and_maximum_simulation_time_need_no_randomness() {
    let (items, _, reed) = catalog();
    let (mut bag, mut skills) = (Inventory::new(1), Skills::default());
    for (percent, delay, ready) in [
        (0, Duration::MAX, true),
        (100, Duration::ZERO, true),
        (100, Duration::from_secs(1), false),
    ] {
        let def =
            ResourceNodeDefinition::new::<Foraging>(1, stack(reed, 1), 0, percent, delay).unwrap();
        let mut node = ResourceNode::new(def);
        let result = gather(
            &mut node,
            Duration::MAX,
            &mut skills,
            &mut bag,
            &items,
            no_draw,
        )
        .unwrap();
        assert_eq!(result.depleted, percent == 100);
        assert_eq!(node.is_available(Duration::MAX), ready);
    }
}
