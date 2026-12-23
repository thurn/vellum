// Generated from the card store by `just card header`: notes go below the end marker.
//! Windreader Sphinx {5}{U}{U}
//! Creature — Sphinx, 3/7
//!
//! Flying
//! Whenever a creature with flying attacks, you may draw a card.
// End of the generated card header.
// Phase draft 24868eb1290b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::WindreaderSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
