// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvester of Souls {4}{B}{B}
//! Creature — Demon, 5/5
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Whenever another nontoken creature dies, you may draw a card.
// End of the generated card header.
// Phase draft ecadf02f5b89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::HarvesterOfSouls
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
