// Generated from the card store by `just card header`: notes go below the end marker.
//! Play of the Game {6}{W}{W}
//! Sorcery
//!
//! Assist (Another player can pay up to {6} of this spell's cost.)
//! Exile all nonland permanents.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlayOfTheGame
    .abilities(&[
        Ability::spell().effect(&exile(permanents(Filter::Not(&Filter::Types(Types::LAND)))))
    ])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
