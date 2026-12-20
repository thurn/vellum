// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Imp {B}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! When this creature enters, you lose 2 life.
// End of the generated card header.
// Phase draft 83374ec73d15: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulImp
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 2))])
    .card();
