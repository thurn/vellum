// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Enforcer {7}
//! Artifact Creature — Myr, 4/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// End of the generated card header.
// Provisional (unread 37cab1eecad3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrEnforcer
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
