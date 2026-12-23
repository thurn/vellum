// Generated from the card store by `just card header`: notes go below the end marker.
//! Qumulox {6}{U}{U}
//! Creature — Beast, 5/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
// End of the generated card header.
// Phase draft 47b82a34d620: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Qumulox
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
