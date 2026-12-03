use crate::{ItemStack, draw};
use std::{fmt, ops::Range, time::Duration};

/// Damage before clamping against the target's remaining health.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Damage(pub u32);

/// Hit points bounded between zero and the starting maximum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Health {
    current: u32,
    max: u32,
}

impl Health {
    /// Starts at full health.
    pub fn new(max: u32) -> Self {
        Self { current: max, max }
    }
    /// Remaining hit points.
    pub fn current(&self) -> u32 {
        self.current
    }
    /// Maximum hit points.
    pub fn max(&self) -> u32 {
        self.max
    }
    /// Whether there are any hit points remaining.
    pub fn is_alive(&self) -> bool {
        self.current > 0
    }
    /// Applies damage and returns hit points lost.
    pub fn take_damage(&mut self, damage: Damage) -> u32 {
        let lost = self.current.min(damage.0);
        self.current -= lost;
        lost
    }
    /// Restores up to full health and returns hit points restored.
    pub fn heal(&mut self, points: u32) -> u32 {
        let restored = (self.max - self.current).min(points);
        self.current += restored;
        restored
    }
}

/// The offensive and defensive ratings of one combatant.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CombatStats {
    /// Relative weight for landing a hit.
    pub attack: u32,
    /// Relative weight for avoiding the opponent's hit.
    pub defence: u32,
    /// Maximum damage from one successful attack.
    pub max_hit: u32,
}

/// Resolves one attack. Zero attack or max hit deals zero damage. Otherwise
/// the chance to hit is `attack / (attack + opposing defence)`. A hit deals
/// a uniform amount from 1 through `max_hit` with a uniform bounded RNG.
///
/// # Panics
///
/// Panics if the RNG returns a value outside the requested half-open range.
pub fn resolve_attack(
    attacker: &CombatStats,
    defender: &CombatStats,
    mut rng: impl FnMut(Range<u64>) -> u64,
) -> Damage {
    if attacker.attack == 0 || attacker.max_hit == 0 {
        return Damage(0);
    }
    let attack = u64::from(attacker.attack);
    if defender.defence > 0 && draw(&mut rng, attack + u64::from(defender.defence)) >= attack {
        return Damage(0);
    }
    Damage(draw(&mut rng, u64::from(attacker.max_hit)) as u32 + 1)
}

/// Initial values for a game-defined non-player character.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NpcDefinition {
    /// Display name.
    pub name: String,
    /// Starting and maximum hit points.
    pub health: u32,
    /// Attack rating.
    pub attack: u32,
    /// Displayed combat level.
    pub level: u32,
    /// Delay before respawn. `None` means the NPC does not respawn.
    pub respawn_after: Option<Duration>,
}

impl NpcDefinition {
    /// Creates a level-one NPC with one hit point, zero attack, and no respawn.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            health: 1,
            attack: 0,
            level: 1,
            respawn_after: None,
        }
    }
    /// Sets starting and maximum health.
    pub fn health(mut self, health: u32) -> Self {
        self.health = health;
        self
    }
    /// Sets the attack rating.
    pub fn attack(mut self, attack: u32) -> Self {
        self.attack = attack;
        self
    }
    /// Sets the combat level.
    pub fn level(mut self, level: u32) -> Self {
        self.level = level;
        self
    }
    /// Enables respawning after this duration.
    pub fn respawn_after(mut self, delay: Duration) -> Self {
        self.respawn_after = Some(delay);
        self
    }
}

/// A weighted drop could not be inserted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LootError {
    /// Drop quantities must be positive.
    EmptyStack,
    /// A zero-weight entry can never be selected.
    ZeroWeight,
    /// Total weight exceeds [`u64::MAX`].
    WeightOverflow,
}

impl fmt::Display for LootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyStack => "drop quantity must be positive",
            Self::ZeroWeight => "drop weight must be positive",
            Self::WeightOverflow => "total drop weight exceeds u64",
        })
    }
}

impl std::error::Error for LootError {}

/// A table that selects one item stack in proportion to its positive integer weight.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LootTable {
    // Exclusive upper bound of each entry's interval, in insertion order.
    entries: Vec<(u64, ItemStack)>,
}

impl LootTable {
    /// Appends a possible drop, retaining the original table on error.
    pub fn add(&mut self, stack: ItemStack, weight: u64) -> Result<(), LootError> {
        if stack.quantity == 0 {
            return Err(LootError::EmptyStack);
        }
        if weight == 0 {
            return Err(LootError::ZeroWeight);
        }
        let total = self.entries.last().map_or(0, |entry| entry.0);
        let end = total.checked_add(weight).ok_or(LootError::WeightOverflow)?;
        self.entries.push((end, stack));
        Ok(())
    }

    /// Selects a drop using one draw in `0..total_weight`. An empty table returns
    /// `None` without drawing.
    ///
    /// # Panics
    ///
    /// Panics if the RNG returns a value outside the requested range.
    pub fn roll(&self, mut rng: impl FnMut(Range<u64>) -> u64) -> Option<ItemStack> {
        let total = self.entries.last()?.0;
        let ticket = draw(&mut rng, total);
        let index = self.entries.partition_point(|(end, _)| *end <= ticket);
        Some(self.entries[index].1)
    }
}
