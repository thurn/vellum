// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Buttoneer {2}{U}
//! Creature — Vedalken Employee, 2/2
//!
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonedButtoneer
    .abilities(&[when_enters(&open_attractions(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
