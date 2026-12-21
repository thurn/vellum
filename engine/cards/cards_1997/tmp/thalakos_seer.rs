// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Seer {U}{U}
//! Creature — Thalakos Wizard, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! When this creature leaves the battlefield, draw a card.
// End of the generated card header.
// Phase draft 3e8d8accd16a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosSeer
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&draw(you(), 1))])
    .card();
