// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Skirge {2}{B}
//! Creature — Phyrexian Imp, 1/1
//!
//! Flying
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 8606fdf4dad4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousSkirge
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
