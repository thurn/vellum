// Generated from the card store by `just card header`: notes go below the end marker.
//! Death's-Head Buzzard {1}{B}{B}
//! Creature — Bird, 2/1
//!
//! Flying
//! When this creature dies, all creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 8ec62d6df7e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathsHeadBuzzard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
