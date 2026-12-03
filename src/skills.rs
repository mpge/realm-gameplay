use std::collections::BTreeMap;

/// Highest attainable skill level.
pub const MAX_LEVEL: u8 = 99;

/// A game-defined skill. Give each distinct skill a unique, persistent name.
pub trait Skill {
    /// The key used for XP storage, resource requirements, and level-up events.
    const NAME: &'static str;
}

/// Total XP needed to reach a level. For `k = level - 1`, the curve is
/// `25k² + 2k³`. Level 1 starts at zero, level 2 at 27, and level 3 at 116.
/// Inputs outside 1 through 99 use the nearest endpoint.
pub const fn xp_for_level(level: u8) -> u64 {
    let level = if level > MAX_LEVEL { MAX_LEVEL } else { level };
    let k = level.saturating_sub(1) as u64;
    k * k * (25 + 2 * k)
}

fn level_for_xp(xp: u64) -> u8 {
    let (mut low, mut high) = (1, MAX_LEVEL);
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if xp_for_level(mid) <= xp {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

/// One threshold crossed by an XP award.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LevelUp {
    /// Name of the skill that advanced.
    pub skill: &'static str,
    /// Newly attained level.
    pub level: u8,
}

/// Per-skill experience totals. A new skill has zero XP and starts at level 1.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Skills {
    xp: BTreeMap<&'static str, u64>,
}

impl Skills {
    /// Returns the skill's accumulated XP.
    pub fn xp<S: Skill>(&self) -> u64 {
        self.xp.get(S::NAME).copied().unwrap_or(0)
    }

    /// Returns the highest level whose threshold has been reached.
    pub fn level<S: Skill>(&self) -> u8 {
        self.level_named(S::NAME)
    }

    /// Grants XP up to the level-99 threshold, returning each newly attained level in order.
    pub fn gain<S: Skill>(&mut self, xp: u64) -> Vec<LevelUp> {
        self.gain_named(S::NAME, xp)
    }

    pub(crate) fn level_named(&self, name: &'static str) -> u8 {
        level_for_xp(self.xp.get(name).copied().unwrap_or(0))
    }

    pub(crate) fn gain_named(&mut self, skill: &'static str, xp: u64) -> Vec<LevelUp> {
        if xp == 0 {
            return Vec::new();
        }
        let total = self.xp.entry(skill).or_default();
        let old = level_for_xp(*total);
        *total = total.saturating_add(xp).min(xp_for_level(MAX_LEVEL));
        (old + 1..=level_for_xp(*total))
            .map(|level| LevelUp { skill, level })
            .collect()
    }
}
