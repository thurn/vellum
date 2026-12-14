// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Drone {1}{B}
//! Creature — Eldrazi Drone, 2/2
//!
//! Devoid (This card has no color.)
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::INGEST])
    .card();
