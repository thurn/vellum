// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Ghoul {B}
//! Creature — Zombie, 2/2
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft b9da292420aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiregrafGhoul
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
