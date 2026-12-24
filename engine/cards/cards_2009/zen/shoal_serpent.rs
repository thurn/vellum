// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoal Serpent {5}{U}
//! Creature — Serpent, 5/5
//!
//! Defender
//! Landfall — Whenever a land you control enters, this creature loses defender until end of turn.
// End of the generated card header.
// Provisional (unread 12a98e0113a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ShoalSerpent
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::LoseKeywords(Keywords::DEFENDER)],
        Duration::EndOfTurn,
    ))])
    .card();
