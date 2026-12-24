// Generated from the card store by `just card header`: notes go below the end marker.
//! General Thunderbolt Ross {W}
//! Legendary Creature — Human Soldier, 1/1
//!
//! First strike
//! Battalion — Whenever General Thunderbolt Ross and at least two other creatures attack, attacking
//! creatures get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread ae9125c2ce5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeneralThunderboltRoss
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
