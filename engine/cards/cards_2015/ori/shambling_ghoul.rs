// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Ghoul {1}{B}
//! Creature — Zombie, 2/3
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 8152c3fb3a29: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingGhoul
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
