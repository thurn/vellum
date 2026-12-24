// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Exposure {2}{G}
//! Enchantment Creature — Nightmare, 5/4
//!
//! As an additional cost to cast this spell, tap two untapped creatures and/or lands you control.
//! Trample
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfExposure
    .keywords(Keywords::TRAMPLE)
    .additional_cost(&[CostPart::tap_n(Filter::AnyOf(&[creature(), land()]), 2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
