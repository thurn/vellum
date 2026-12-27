// Generated from the card store by `just card header`: notes go below the end marker.
//! Jelenn Sphinx {3}{W}{U}
//! Creature — Sphinx, 1/5
//!
//! Flying, vigilance
//! Whenever this creature attacks, other attacking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JelennSphinx
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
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
