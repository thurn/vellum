// Generated from the card store by `just card header`: notes go below the end marker.
//! Blanket of Night {1}{B}{B}
//! Enchantment
//!
//! Each land is a Swamp in addition to its other land types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlanketOfNight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(land()),
        condition: None,
        modifications: &[Modification::AddSubtype(Subtype::Swamp)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
