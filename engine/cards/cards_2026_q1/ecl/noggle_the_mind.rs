// Generated from the card store by `just card header`: notes go below the end marker.
//! Noggle the Mind {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature loses all abilities and is a colorless Noggle with base power and toughness
//! 1/1. (It loses all colors and all other creature types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoggleTheMind
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetColors(Colors::NONE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetSubtype(Subtype::Noggle),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
