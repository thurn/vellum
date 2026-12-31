// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravebane Zombie {3}{B}
//! Creature — Zombie, 3/2
//!
//! If this creature would die, put it on top of its owner's library instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravebaneZombie
    .abilities(&[Ability::replacing(&Replacement::this_dies_to(
        Zone::Library,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
