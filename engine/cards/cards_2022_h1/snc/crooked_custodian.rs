// Generated from the card store by `just card header`: notes go below the end marker.
//! Crooked Custodian {1}{B}
//! Creature — Ogre Rogue, 3/2
//!
//! This creature enters tapped.
// End of the generated card header.
// Phase draft ebdb323c6b0a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrookedCustodian
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
