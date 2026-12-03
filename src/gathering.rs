use crate::{
    Inventory, InventoryError, ItemRegistry, ItemStack, LevelUp, MAX_LEVEL, Skill, Skills, draw,
};
use std::{fmt, ops::Range, time::Duration};

/// An invalid resource definition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceError {
    /// Required level must be between 1 and [`MAX_LEVEL`].
    InvalidLevel,
    /// A successful gather must yield at least one unit.
    EmptyYield,
    /// Depletion percentage must be between 0 and 100 inclusive.
    InvalidChance,
}

impl fmt::Display for ResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLevel => "required level must be between 1 and 99",
            Self::EmptyYield => "a gather must yield at least one item",
            Self::InvalidChance => "depletion percentage must be between 0 and 100",
        })
    }
}

impl std::error::Error for ResourceError {}

/// The rewards and availability rules shared by instances of a resource.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResourceNodeDefinition {
    skill: &'static str,
    required_level: u8,
    yield_stack: ItemStack,
    xp: u64,
    depletion_percent: u8,
    respawn_after: Duration,
}

impl ResourceNodeDefinition {
    /// Defines a node for skill `S`. Requires a reachable level, a positive
    /// yield, and an integer depletion percentage from 0 through 100.
    pub fn new<S: Skill>(
        required_level: u8,
        yield_stack: ItemStack,
        xp: u64,
        depletion_percent: u8,
        respawn_after: Duration,
    ) -> Result<Self, ResourceError> {
        if !(1..=MAX_LEVEL).contains(&required_level) {
            return Err(ResourceError::InvalidLevel);
        }
        if yield_stack.quantity == 0 {
            return Err(ResourceError::EmptyYield);
        }
        if depletion_percent > 100 {
            return Err(ResourceError::InvalidChance);
        }
        Ok(Self {
            skill: S::NAME,
            required_level,
            yield_stack,
            xp,
            depletion_percent,
            respawn_after,
        })
    }

    /// Returns the skill name and minimum level needed.
    pub fn requirement(&self) -> (&'static str, u8) {
        (self.skill, self.required_level)
    }
    /// Returns the items awarded per successful gather.
    pub fn yield_stack(&self) -> ItemStack {
        self.yield_stack
    }
    /// Returns the XP awarded to the required skill on success, subject to the level cap.
    pub fn xp(&self) -> u64 {
        self.xp
    }
    /// Returns the percentage chance of depletion after a successful gather.
    pub fn depletion_percent(&self) -> u8 {
        self.depletion_percent
    }
    /// Returns the time between depletion and availability.
    pub fn respawn_after(&self) -> Duration {
        self.respawn_after
    }
}

/// A single gatherable node with independent depletion state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceNode {
    definition: ResourceNodeDefinition,
    depleted_at: Option<Duration>,
}

impl ResourceNode {
    /// Spawns an available node from its definition.
    pub fn new(definition: ResourceNodeDefinition) -> Self {
        Self {
            definition,
            depleted_at: None,
        }
    }

    /// Returns this node's shared rules.
    pub fn definition(&self) -> &ResourceNodeDefinition {
        &self.definition
    }

    /// Whether this node has respawned at the given simulation time.
    pub fn is_available(&self, now: Duration) -> bool {
        self.depleted_at.is_none_or(|at| {
            now.checked_sub(at)
                .is_some_and(|elapsed| elapsed >= self.definition.respawn_after)
        })
    }
}

/// The result of a successful attempt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GatherOutcome {
    /// Items added to the inventory.
    pub received: ItemStack,
    /// Skill thresholds crossed by the reward.
    pub level_ups: Vec<LevelUp>,
    /// Whether this attempt triggered the node's respawn timer.
    pub depleted: bool,
}

/// Reason a gather was rejected before awarding items or XP or consuming a random draw.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GatherError {
    /// The node has not respawned.
    Depleted,
    /// The gatherer lacks the required level.
    LevelTooLow,
    /// The inventory could not receive the entire yield.
    Inventory(InventoryError),
}

impl fmt::Display for GatherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Depleted => f.write_str("resource is depleted"),
            Self::LevelTooLow => f.write_str("required skill level has not been reached"),
            Self::Inventory(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for GatherError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Inventory(error) => Some(error),
            _ => None,
        }
    }
}

/// Attempts to gather at `now` on the caller's monotonic simulation clock.
/// On success, credits the yield and XP and checks depletion. Chances of 0%
/// and 100% are deterministic. Other chances draw once from `0..100`.
///
/// # Panics
///
/// Panics if the supplied random draw falls outside the requested range.
pub fn gather(
    node: &mut ResourceNode,
    now: Duration,
    skills: &mut Skills,
    inventory: &mut Inventory,
    items: &ItemRegistry,
    mut rng: impl FnMut(Range<u64>) -> u64,
) -> Result<GatherOutcome, GatherError> {
    let def = &node.definition;
    if !node.is_available(now) {
        return Err(GatherError::Depleted);
    }
    if skills.level_named(def.skill) < def.required_level {
        return Err(GatherError::LevelTooLow);
    }
    inventory
        .add(def.yield_stack.item, def.yield_stack.quantity, items)
        .map_err(GatherError::Inventory)?;
    let depleted = match def.depletion_percent {
        0 => false,
        100 => true,
        chance => draw(&mut rng, 100) < u64::from(chance),
    };
    node.depleted_at = depleted.then_some(now);
    Ok(GatherOutcome {
        received: def.yield_stack,
        level_ups: skills.gain_named(def.skill, def.xp),
        depleted,
    })
}
