// Generated from the card store by `just card header`: notes go below the end marker.
//! Mary Jane Watson {1}{G/W}
//! Legendary Creature — Human Performer, 2/2
//!
//! Whenever a Spider you control enters, draw a card. This ability triggers only once each turn.
// End of the generated card header.
// Phase draft ee0c323d2b25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Spider),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MaryJaneWatson
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&draw(you(), 1))])
    .card();
