// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of the Dryads {2}{G}
//! Enchantment — Aura
//!
//! Enchant permanent
//! Enchanted permanent is a colorless Forest land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongOfTheDryads
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetColors(Colors::NONE),
                Modification::SetTypes(Types::LAND),
                Modification::SetLandTypes(BasicLandTypes::FOREST),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
