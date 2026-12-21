// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyswimmer Koi {3}{U}
//! Creature — Fish, 3/3
//!
//! Flying
//! Whenever an artifact you control enters, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Phase draft ace07093f62d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SkyswimmerKoi
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .card();
