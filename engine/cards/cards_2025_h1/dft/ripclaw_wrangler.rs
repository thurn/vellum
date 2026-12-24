// Generated from the card store by `just card header`: notes go below the end marker.
//! Ripclaw Wrangler {3}{B}
//! Artifact — Vehicle, 4/3
//!
//! When this Vehicle enters, each opponent discards a card.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipclawWrangler
    .abilities(&[when_enters(&discard(each_opponent(), 1)), Ability::crew(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
