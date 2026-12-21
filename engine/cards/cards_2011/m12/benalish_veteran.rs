// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Veteran {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 1597564ea2fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishVeteran
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
