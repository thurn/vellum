// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist Intruder {1}{U}
//! Creature — Eldrazi Drone, 1/2
//!
//! Devoid (This card has no color.)
//! Flying
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
// End of the generated card header.
// Phase draft 6277931b8973: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistIntruder
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[Ability::INGEST])
    .card();
