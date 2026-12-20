// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonfolk Puzzlemaker {2}{U}
//! Artifact Creature — Moonfolk Wizard, 1/4
//!
//! Flying
//! Whenever this creature becomes tapped, scry 1.
// End of the generated card header.
// Phase draft 35a55713f690: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonfolkPuzzlemaker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&scry(you(), 1))])
    .card();
