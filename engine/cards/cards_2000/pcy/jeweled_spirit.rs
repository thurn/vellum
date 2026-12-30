// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeweled Spirit {3}{W}{W}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Sacrifice two lands: This creature gains protection from artifacts or from the color of your
//! choice until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeweledSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(land(), 2)])).effect(&modify(
            this(),
            &[Modification::AddProtection(
                Protection::ArtifactOrChosenColor,
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
