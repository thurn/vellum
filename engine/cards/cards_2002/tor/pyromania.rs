// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromania {2}{R}
//! Enchantment
//!
//! {1}{R}, Discard a card at random: This enchantment deals 1 damage to any target.
//! {1}{R}, Sacrifice this enchantment: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyromania
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::discard_at_random(1)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
