// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskhunter Bat {1}{B}
//! Creature — Bat, 1/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Flying
// End of the generated card header.
// Phase draft 7b9d0b1e89b3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskhunterBat
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::bloodthirst(1)])
    .card();
