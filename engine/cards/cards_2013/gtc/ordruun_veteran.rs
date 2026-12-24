// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordruun Veteran {2}{R}{W}
//! Creature — Minotaur Soldier, 3/1
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gains
//! double strike until end of turn. (It deals both first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (unread 604d1c386844, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrdruunVeteran
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
