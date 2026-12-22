// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Observer {4}{G}{G}
//! Creature — Treefolk, 6/6
//!
//! Whenever a creature you control with toughness 4 or greater dies, draw a card.
// End of the generated card header.
// Phase draft 5edecc553619: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        toughness_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::UlvenwaldObserver
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1))])
    .card();
