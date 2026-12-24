// Generated from the card store by `just card header`: notes go below the end marker.
//! Warmind Infantry {2}{R}
//! Creature — Elemental Soldier, 2/3
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gets
//! +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 70808be971c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarmindInfantry
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
