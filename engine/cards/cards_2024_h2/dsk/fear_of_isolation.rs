// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Isolation {1}{U}
//! Enchantment Creature — Nightmare, 2/3
//!
//! As an additional cost to cast this spell, return a permanent you control to its owner's hand.
//! Flying
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfIsolation
    .keywords(Keywords::FLYING)
    .additional_cost(&[CostPart::return_to_hand(Filter::Any)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
