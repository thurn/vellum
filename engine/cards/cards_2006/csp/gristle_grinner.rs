// Generated from the card store by `just card header`: notes go below the end marker.
//! Gristle Grinner {4}{B}
//! Creature — Zombie, 3/3
//!
//! Whenever a creature dies, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread f2df22f2cba8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GristleGrinner
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
