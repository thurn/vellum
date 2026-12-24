// Generated from the card store by `just card header`: notes go below the end marker.
//! Panther Robot {10}
//! Artifact Creature — Cat Robot, 8/8
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Reach, trample
// End of the generated card header.
// Provisional (unread aee2a2f5da40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PantherRobot
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
