// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Champion {2}{W}
//! Creature — Soltari Soldier, 2/2
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature attacks, other creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariChampion
    .keywords(Keywords::SHADOW)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
