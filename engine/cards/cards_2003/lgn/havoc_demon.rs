// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Demon {5}{B}{B}
//! Creature — Demon, 5/5
//!
//! Flying
//! When this creature dies, all creatures get -5/-5 until end of turn.
// End of the generated card header.
// Provisional (unread 5fb0db0bf7f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocDemon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-5, -5)],
        Duration::EndOfTurn,
    ))])
    .card();
