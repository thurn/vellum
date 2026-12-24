// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Greathorn {3}{W}
//! Creature — Beast, 2/3
//!
//! First strike
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread b15f42b6d2c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OnduGreathorn
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
