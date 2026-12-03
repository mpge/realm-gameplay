# Realm Gameplay

<h3 align="center">Inventory, progression and combat rules you can run inside any Rust game loop.</h3>

<p align="center">
  <a href="#quick-start"><b>Quick start</b></a> &nbsp;·&nbsp;
  <a href="src/lib.rs"><b>Gameplay API</b></a> &nbsp;·&nbsp;
  <a href="tests/gameplay/main.rs"><b>Tests</b></a>
</p>

```rust
use realm_gameplay::{Inventory, Item, ItemDefinition, ItemRegistry};

struct Acorn;

impl Item for Acorn {
    fn definition() -> ItemDefinition {
        ItemDefinition::new("Acorn").stackable(true)
    }
}

fn main() {
    let mut items = ItemRegistry::default();
    let acorn = items.register::<Acorn>().unwrap();
    let mut pack = Inventory::new(1);
    let mut chest = Inventory::new(1);
    pack.add(acorn, 12, &items).unwrap();
    pack.transfer(&mut chest, acorn, 5, &items).unwrap();
    assert_eq!((pack.count(acorn), chest.count(acorn)), (7, 5));
}
```

## What is Realm Gameplay?

Realm Gameplay provides items, inventories, equipment, skills, resource gathering, combat, loot, and two-party trades for Rust games. It uses the standard library and runs in any game loop.

<table>
<tr>
<td width="63%" valign="middle">

### Share one item definition

Register an `Item` once and use its `ItemId` in inventory slots and loot tables. Override `Item::key()` with a permanent key if stored IDs need to survive a Rust type rename. [Items and identity](src/items.rs)

</td>
<td width="37%" align="center">

<code>Acorn → ItemId</code><br>
<code>pack: 7    chest: 5</code>

</td>
</tr>
<tr>
<td width="37%" align="center">

<code>available → harvest → depleted</code><br>
<code>respawn deadline → available</code>

</td>
<td width="63%" valign="middle">

### Advance on simulation time

A resource node describes the skill level, yield, XP and respawn delay. Pass time and a random draw function into `gather` to control when a depleted node becomes available again. [Gathering rules](src/gathering.rs)

</td>
</tr>
<tr>
<td width="63%" valign="middle">

### Agree on both sides of a trade

Changing either offer advances its revision and clears both acceptances. Completion checks the inventories and applies the exchange atomically, including when outgoing items free the slots needed for incoming items. [Trade settlement](src/trade.rs)

</td>
<td width="37%" align="center">

<code>rev 2: both accepted</code><br>
<code>edit → rev 3: both pending</code>

</td>
</tr>
</table>

## Features

<table>
<tr>
<td width="33%" valign="top">

**Items**

- Keyed definitions and registries
- Stacking and tradeability flags

</td>
<td width="33%" valign="top">

**Inventory**

- Fixed slots and equipment slots
- Atomic inventory transfers

</td>
<td width="33%" valign="top">

**Skills**

- XP thresholds through level 99
- An event for each level crossed

</td>
</tr>
<tr>
<td width="33%" valign="top">

**Gathering**

- Level gates, yields and XP
- Depletion rolls and timed regrowth

</td>
<td width="33%" valign="top">

**Combat**

- Health, damage and combat stats
- NPC definitions and weighted loot

</td>
<td width="33%" valign="top">

**Trade**

- Per-party offers and acceptance
- Revision checks and atomic settlement

</td>
</tr>
</table>

## Built with

<img src="https://img.shields.io/badge/Rust-294B46?style=for-the-badge&amp;logo=rust&amp;logoColor=white" alt="Rust">

The crate uses the Rust standard library. The caller supplies the simulation clock and bounded random draws.

## Quick start

With Rust 1.99 or newer and Cargo, add the crate to an existing Rust project.

```sh
cargo add --git https://github.com/mpge/realm-gameplay realm-gameplay
```

Run the example in a binary crate. The assertion checks both owners after one transfer. The [inventory tests](tests/gameplay/inventory.rs) also exercise transfers into full inventories.

## Learn more

| Topic | Reference |
| --- | --- |
| Progression | [Skill curve](src/skills.rs) · [Gathering tests](tests/gameplay/progression.rs) |
| Encounters and trades | [Combat and loot](src/combat.rs) · [Trade tests](tests/gameplay/trade.rs) |

## License

[MIT License](LICENSE), copyright © 2026 Matthew Gros.

Realm is an independent project and is not affiliated with or endorsed by Laravel Holdings Inc.
