// Generated from the card store by `just card header`: notes go below the end marker.
//! Moroii {2}{U}{B}
//! Creature — Vampire, 4/4
//!
//! Flying
//! At the beginning of your upkeep, you lose 1 life.
// End of the generated card header.
// Phase draft 274ce1e0a972: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moroii
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 1)),
    ])
    .card();
