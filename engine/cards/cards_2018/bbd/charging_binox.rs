// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Binox {7}{G}
//! Creature — Beast, 7/5
//!
//! Assist (Another player can pay up to {7} of this spell's cost.)
//! Trample
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingBinox
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
