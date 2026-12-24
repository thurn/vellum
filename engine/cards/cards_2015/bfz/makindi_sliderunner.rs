// Generated from the card store by `just card header`: notes go below the end marker.
//! Makindi Sliderunner {1}{R}
//! Creature — Beast, 2/1
//!
//! Trample
//! Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft e67eeb174fca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
