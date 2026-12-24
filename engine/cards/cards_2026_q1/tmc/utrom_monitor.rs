// Generated from the card store by `just card header`: notes go below the end marker.
//! Utrom Monitor {4}{U}
//! Artifact Creature — Utrom Scientist, 3/3
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread 60dbd1929705, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtromMonitor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)])
    .card();
