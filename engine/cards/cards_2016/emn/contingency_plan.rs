// Generated from the card store by `just card header`: notes go below the end marker.
//! Contingency Plan {1}{U}
//! Sorcery
//!
//! Surveil 5. (Look at the top five cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Phase draft a4e7dc46a3ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContingencyPlan
    .abilities(&[Ability::spell().effect(&surveil(you(), 5))])
    .card();
