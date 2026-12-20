// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Nectar {1}{W}
//! Sorcery
//!
//! You gain 4 life.
// End of the generated card header.
// Phase draft b2e107bdb1df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredNectar
    .abilities(&[Ability::spell().effect(&gain_life(you(), 4))])
    .card();
