// Generated from the card store by `just card header`: notes go below the end marker.
//! Malcator's Watcher {1}{U}
//! Artifact Creature — Phyrexian Drone, 1/1
//!
//! Flying, vigilance
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 1b8f38b22281: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalcatorsWatcher
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
