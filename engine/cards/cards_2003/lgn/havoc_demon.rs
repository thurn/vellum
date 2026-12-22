// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Demon {5}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! When this creature dies, all creatures get -5/-5 until end of turn.
// End of the generated card header.
// Phase draft 5fb0db0bf7f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocDemon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-5, -5)],
        Duration::EndOfTurn,
    ))])
    .card();
