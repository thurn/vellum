// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist of the Archives {2}{U}
//! Creature — Spirit, 0/4
//!
//! Defender
//! At the beginning of your upkeep, scry 1. (Look at the top card of your library. You may put that
//! card on the bottom.)
// End of the generated card header.
// Phase draft ba82206d0161: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeistOfTheArchives
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&scry(you(), 1)),
    ])
    .card();
