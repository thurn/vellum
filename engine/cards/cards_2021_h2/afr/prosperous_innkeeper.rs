// Generated from the card store by `just card header`: notes go below the end marker.
//! Prosperous Innkeeper {1}{G}
//! Creature — Halfling Citizen, 1/1
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Whenever another creature you control enters, you gain 1 life.
// End of the generated card header.
// Phase draft bfb473042077: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ProsperousInnkeeper
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
