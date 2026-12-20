// Generated from the card store by `just card header`: notes go below the end marker.
//! Morningtide {1}{W}
//! Sorcery
//!
//! Exile all graveyards.
// End of the generated card header.
// Phase draft 072e39d62c25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Morningtide
    .abilities(&[Ability::spell().effect(&exile(Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::Any,
    }))])
    .card();
