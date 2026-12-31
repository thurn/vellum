// Generated from the card store by `just card header`: notes go below the end marker.
//! Petting Zookeeper {2}{G}
//! Creature — Elf Employee, 0/4
//!
//! Reach
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PettingZookeeper
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&open_attractions(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
