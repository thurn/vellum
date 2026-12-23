// Generated from the card store by `just card header`: notes go below the end marker.
//! Fateful Discovery {3}{U}{U}
//! Enchantment
//!
//! Whenever an artifact you control enters, draw a card.
// End of the generated card header.
// Phase draft 5e2e13638ab2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FatefulDiscovery
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
