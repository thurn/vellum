// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Spirit {2}{B}{B}
//! Creature — Spirit, 4/3
//!
//! Flying
//! When this creature enters, you lose 4 life.
// End of the generated card header.
// Phase draft 4b10ae6871ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampiricSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 4))])
    .card();
