// Generated from the card store by `just card header`: notes go below the end marker.
//! Debris Beetle {2}{B}{G}
//! Artifact — Vehicle, 6/6
//!
//! Trample
//! When this Vehicle enters, each opponent loses 3 life and you gain 3 life.
//! Crew 2
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DebrisBeetle
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&sequence(&[
            lose_life(each_opponent(), 3),
            gain_life(you(), 3),
        ])),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
