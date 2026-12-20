// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Captain {3}{W}
//! Creature — Human Knight, 3/3
//!
//! When this creature enters, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 989fc96f0af3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringCaptain
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
