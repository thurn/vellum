// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolt Hound {2}{R}
//! Creature — Elemental Dog, 2/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Whenever this creature attacks, other creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoltHound
    .keywords(Keywords::HASTE)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
