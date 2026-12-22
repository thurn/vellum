// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Ogre {2}{R}
//! Creature — Ogre Warrior, 2/2
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! First strike (This creature deals combat damage before creatures without first strike.)
// End of the generated card header.
// Phase draft 222552ba2480: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodOgre
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::bloodthirst(1)])
    .card();
