// Generated from the card store by `just card header`: notes go below the end marker.
//! Tanglespan Lookout {2}{G}
//! Creature — Satyr, 2/3
//!
//! Whenever an Aura you control enters, draw a card.
// End of the generated card header.
// Phase draft 4e8598507069: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TanglespanLookout
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
