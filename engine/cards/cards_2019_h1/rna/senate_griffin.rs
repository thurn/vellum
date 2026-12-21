// Generated from the card store by `just card header`: notes go below the end marker.
//! Senate Griffin {2}{W/U}{W/U}
//! Creature — Griffin, 3/2
//!
//! Flying
//! When this creature enters, scry 1.
// End of the generated card header.
// Phase draft dff8cc1c8614: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SenateGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
