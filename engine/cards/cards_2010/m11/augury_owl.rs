// Generated from the card store by `just card header`: notes go below the end marker.
//! Augury Owl {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, scry 3. (Look at the top three cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft e8de9e1d40a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuguryOwl
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 3))])
    .card();
