// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven of Enduring Hope {4}{W}
//! Creature — Bird Cleric, 3/3
//!
//! Flying
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft f1a68e92161c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenOfEnduringHope
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
