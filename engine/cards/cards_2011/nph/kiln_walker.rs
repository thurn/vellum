// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiln Walker {3}
//! Artifact Creature — Phyrexian Construct, 0/3
//!
//! Whenever this creature attacks, it gets +3/+0 until end of turn.
// End of the generated card header.
// Phase draft 25ba36c83c40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KilnWalker
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(3, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
