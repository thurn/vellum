// Generated from the card store by `just card header`: notes go below the end marker.
//! Frogify {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses all abilities and is a blue Frog creature with base power and toughness
//! 1/1. (It loses all other card types and creature types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frogify
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetTypes(Types::CREATURE),
                Modification::SetColors(Colors::BLUE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetSubtype(Subtype::Frog),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
