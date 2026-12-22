// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Nightstalker {B}{B}
//! Creature — Nightstalker, 1/1
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft e1d0fd06c267: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingNightstalker
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
