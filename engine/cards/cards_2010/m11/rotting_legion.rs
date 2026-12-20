// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotting Legion {4}{B}
//! Creature — Zombie, 4/5
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft b02c4753c10e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RottingLegion
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
