// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent Venom {2}{B}
//! Legendary Creature — Symbiote Soldier Hero, 2/3
//!
//! Flash
//! Menace
//! Whenever another nontoken creature you control dies, you draw a card and lose 1 life.
// End of the generated card header.
// Phase draft b2f7a1e6c9fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AgentVenom
    .keywords(Keywords::FLASH.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))
    ])
    .card();
