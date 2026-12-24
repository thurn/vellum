// Generated from the card store by `just card header`: notes go below the end marker.
//! Malamet War Scribe {3}{W}{W}
//! Creature — Cat Warrior, 4/3
//!
//! When this creature enters, creatures you control get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread fff8e8a1e401, rulings, ui): `just set debt` says what is left to settle.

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
