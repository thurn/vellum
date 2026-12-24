// Generated from the card store by `just card header`: notes go below the end marker.
//! Grove Rumbler {2}{R}{G}
//! Creature — Elemental, 3/3
//!
//! Trample
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 28e17b125d18, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GroveRumbler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
