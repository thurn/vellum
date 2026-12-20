// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Reaper {3}{B}{B}{B}
//! Creature — Horror, 6/5
//!
//! Flying
//! When this creature enters, you lose 5 life.
// End of the generated card header.
// Phase draft ccfd297bf496: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadReaper
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 5))])
    .card();
