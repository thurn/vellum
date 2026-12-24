// Generated from the card store by `just card header`: notes go below the end marker.
//! Makindi Sliderunner {1}{R}
//! Creature — Beast, 2/1
//!
//! Trample
//! Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread e67eeb174fca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MakindiSliderunner
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
