// Generated from the card store by `just card header`: notes go below the end marker.
//! Coerced to Kill {3}{U}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! Enchanted creature has base power and toughness 1/1, has deathtouch, and is an Assassin in
//! addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoercedToKill
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::AddSubtype(Subtype::Assassin),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
