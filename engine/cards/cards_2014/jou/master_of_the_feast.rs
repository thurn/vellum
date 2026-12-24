// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of the Feast {1}{B}{B}
//! Enchantment Creature — Demon, 5/5
//!
//! Flying
//! At the beginning of your upkeep, each opponent draws a card.
// End of the generated card header.
// Phase draft 6c6d881dee85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfTheFeast
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&draw(each_opponent(), 1)),
    ])
    .card();
