// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Crow {2}{B}
//! Creature — Zombie Bird, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! This creature enters tapped.
// End of the generated card header.
// Phase draft dab3684725ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionCrow
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
