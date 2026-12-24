// Generated from the card store by `just card header`: notes go below the end marker.
//! Civic Stalwart {3}{W}
//! Creature — Elephant Soldier, 3/3
//!
//! When this creature enters, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 5bafb6be6e5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CivicStalwart
    .abilities(&[when_enters(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
