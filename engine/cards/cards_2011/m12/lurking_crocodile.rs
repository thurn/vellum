// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Crocodile {2}{G}
//! Creature — Crocodile, 2/2
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// End of the generated card header.
// Phase draft 88de47aeefac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingCrocodile
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::bloodthirst(1)])
    .card();
