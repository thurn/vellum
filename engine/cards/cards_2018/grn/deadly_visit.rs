// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Visit {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Phase draft a5161fbad988: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadlyVisit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), surveil(you(), 2)]))])
    .card();
