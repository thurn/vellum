// Generated from the card store by `just card header`: notes go below the end marker.
//! Panther Robot {10}
//! Artifact Creature — Cat Robot, 8/8
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Reach, trample
// End of the generated card header.
// Phase draft aee2a2f5da40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PantherRobot
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
