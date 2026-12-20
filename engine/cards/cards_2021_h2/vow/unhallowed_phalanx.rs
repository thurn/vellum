// Generated from the card store by `just card header`: notes go below the end marker.
//! Unhallowed Phalanx {4}{B}
//! Creature — Zombie Soldier, 1/13
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 0a6d78c35bf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnhallowedPhalanx
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
