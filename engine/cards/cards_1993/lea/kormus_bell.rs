// Generated from the card store by `just card header`: notes go below the end marker.
//! Kormus Bell {4}
//! Artifact
//!
//! All Swamps are 1/1 black creatures that are still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KormusBell
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Swamp)),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::SetColors(Colors::BLACK),
            Modification::AddTypes(Types::CREATURE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
