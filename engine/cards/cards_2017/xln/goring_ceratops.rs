// Generated from the card store by `just card header`: notes go below the end marker.
//! Goring Ceratops {5}{W}{W}
//! Creature — Dinosaur, 3/3
//!
//! Double strike
//! Whenever this creature attacks, other creatures you control gain double strike until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoringCeratops
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
