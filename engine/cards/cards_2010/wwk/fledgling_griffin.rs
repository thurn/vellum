// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Griffin {1}{W}
//! Creature — Griffin, 2/2
//!
//! Landfall — Whenever a land you control enters, this creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 0c79d2da0e3f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FledglingGriffin
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
