// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifecreed Duo {1}{W}
//! Creature — Bat Bird, 1/2
//!
//! Flying
//! Whenever another creature you control enters, you gain 1 life.
// End of the generated card header.
// Phase draft 1a2d7505df93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LifecreedDuo
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
