// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Guardian {4}{U}
//! Artifact Creature — Robot Artificer, 3/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
// End of the generated card header.
// Provisional (unread df828bacaf78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryGuardian
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
