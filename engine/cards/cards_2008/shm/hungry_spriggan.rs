// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Spriggan {2}{G}
//! Creature — Goblin Warrior, 1/1
//!
//! Trample
//! Whenever this creature attacks, it gets +3/+3 until end of turn.
// End of the generated card header.
// Phase draft ca53791650ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungrySpriggan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
