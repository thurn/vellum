// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth-Origin Yak {3}{W}
//! Creature — Ox, 2/4
//!
//! When this creature enters, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft f6bf3a57e659: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthOriginYak
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
