// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake Thrasher {2}{U}
//! Creature — Merfolk Soldier, 1/1
//!
//! Whenever a permanent you control becomes untapped, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 654e6cd64425: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeThrasher
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_untapped(vellum_card::Subject::A(Filter::Whose(&Players::You))) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
