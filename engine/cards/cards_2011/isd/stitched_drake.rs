// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitched Drake {1}{U}{U}
//! Creature — Zombie Drake, 3/4
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! Flying
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StitchedDrake
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .keywords(Keywords::FLYING)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
