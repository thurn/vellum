// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Regisaur {2}{B}
//! Creature — Zombie Dinosaur, 7/6
//!
//! At the beginning of your upkeep, discard a card.
// End of the generated card header.
// Phase draft 10b993301fd8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottingRegisaur
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&discard(you(), 1)),
    ])
    .card();
