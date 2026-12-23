// Generated from the card store by `just card header`: notes go below the end marker.
//! Somber Hoverguard {5}{U}
//! Creature — Drone, 3/2
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
// End of the generated card header.
// Phase draft 9cc244185c60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomberHoverguard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
