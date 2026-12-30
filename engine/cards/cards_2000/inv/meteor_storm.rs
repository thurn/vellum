// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Storm {R}{G}
//! Enchantment
//!
//! {2}{R}{G}, Discard two cards at random: This enchantment deals 4 damage to any target.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeteorStorm
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}{G}"),
        &[CostPart::discard_at_random(2)],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(4))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Meteor Storm discards two cards at random and deals 4 damage to its target",
    )
    .battlefield(
        P0,
        &[
            Card::MeteorStorm,
            Card::Mountain,
            Card::Mountain,
            Card::Forest,
            Card::Forest,
        ],
    )
    .hand(P0, &[Card::Island, Card::Island])
    .actions(&[
        ME.activates(Card::MeteorStorm, 0),
        ME.targets_player(THEM),
        Resolve,
        ME.has(Zone::Graveyard, Card::Island, 2),
        THEM.life(16),
    ])];
}
