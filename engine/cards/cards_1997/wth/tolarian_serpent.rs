// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolarian Serpent {5}{U}{U}
//! Creature — Serpent, 7/7
//!
//! At the beginning of your upkeep, mill seven cards.
// End of the generated card header.
// Phase draft f824ac9b5edc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TolarianSerpent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&mill(you(), 7)),
    ])
    .card();
