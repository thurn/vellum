// Generated from the card store by `just card header`: notes go below the end marker.
//! Frogmite {4}
//! Artifact Creature — Frog, 2/2
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// End of the generated card header.
// Phase draft aa828c6de334: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frogmite
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
