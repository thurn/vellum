// Generated from the card store by `just card header`: notes go below the end marker.
//! Somber Hoverguard {5}{U}
//! Creature — Drone, 3/2
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
// End of the generated card header.
// Provisional (unread 9cc244185c60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SomberHoverguard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
