// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana's Emissary {1}{W}{B}
//! Creature — Vampire Cleric Ally, 2/2
//!
//! Flying
//! At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Phase draft d9dbeb00f92a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DranasEmissary
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
