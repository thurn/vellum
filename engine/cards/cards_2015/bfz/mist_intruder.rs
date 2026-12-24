// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist Intruder {1}{U}
//! Creature — Eldrazi Drone, 1/2
//!
//! Devoid (This card has no color.)
//! Flying
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
// End of the generated card header.
// Provisional (unread 6277931b8973, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistIntruder
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[Ability::INGEST])
    .card();
