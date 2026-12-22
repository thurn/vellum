// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's-Head Buzzard {1}{B}{B}
//! Creature — Bird, 2/1
//!
//! Flying
//! When this creature dies, all creatures get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 8ec62d6df7e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathsHeadBuzzard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
