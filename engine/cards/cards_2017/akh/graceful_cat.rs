// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Cat {2}{W}
//! Creature — Cat, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 6ffef4ed33bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulCat
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
