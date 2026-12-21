// Generated from the card store by `just card header`: notes go below the end marker.
//! Borderland Marauder {1}{R}
//! Creature — Human Warrior, 1/2
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 1c1145470c5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorderlandMarauder
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
