// Generated from the card store by `just card header`: notes go below the end marker.
//! Malamet War Scribe {3}{W}{W}
//! Creature — Cat Warrior, 4/3
//!
//! When this creature enters, creatures you control get +2/+1 until end of turn.
// End of the generated card header.
// Phase draft fff8e8a1e401: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalametWarScribe
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
