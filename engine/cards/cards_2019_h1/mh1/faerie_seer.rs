// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Seer {U}
//! Creature — Faerie Wizard, 1/1
//!
//! Flying
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft 75fec19d5363: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieSeer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
