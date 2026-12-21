// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfastness {1}{W}
//! Sorcery
//!
//! Creatures you control get +0/+3 until end of turn.
// End of the generated card header.
// Phase draft abbd384e04c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Steadfastness
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
