// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Hellion {6}{R}
//! Creature — Hellion, 5/4
//!
//! Assist (Another player can pay up to {6} of this spell's cost.)
//! Trample, haste
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaHellion
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
