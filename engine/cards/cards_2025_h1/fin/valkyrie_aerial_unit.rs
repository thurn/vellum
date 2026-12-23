// Generated from the card store by `just card header`: notes go below the end marker.
//! Valkyrie Aerial Unit {5}{U}{U}
//! Artifact Creature — Construct, 5/4
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Flying
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValkyrieAerialUnit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        when_enters(&surveil(you(), 2)),
    ])
    .card();
