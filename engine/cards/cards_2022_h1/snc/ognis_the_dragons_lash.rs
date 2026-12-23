// Generated from the card store by `just card header`: notes go below the end marker.
//! Ognis, the Dragon's Lash {1}{B/R}{R}{R/G}
//! Legendary Creature — Lizard Warrior, 3/3
//!
//! Haste
//! Whenever a creature you control with haste attacks, create a tapped Treasure token.
// End of the generated card header.
// Phase draft 98d6d8b7477a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::HASTE),
    ])),
);

pub static CARD: CardDef = Printed::OgnisTheDragonsLash
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tapped_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
