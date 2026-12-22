// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Trooper {1}{W}
//! Creature — Soltari Soldier, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever this creature attacks, it gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 22c983279f60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariTrooper
    .keywords(Keywords::SHADOW)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
