// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Harness {U}
//! Enchantment — Aura
//!
//! Enchant red or green creature
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! You control enchanted creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindHarness
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::GREEN)]),
        ]))),
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
