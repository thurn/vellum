// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent Whiptail {3}{R}
//! Creature — Wurm, 4/2
//!
//! Landfall — Whenever a land you control enters, this creature gains first strike until end of
//! turn.
// End of the generated card header.
// Phase draft e4ffa64972e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BelligerentWhiptail
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
