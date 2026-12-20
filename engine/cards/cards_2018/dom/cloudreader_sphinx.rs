// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudreader Sphinx {4}{U}
//! Creature — Sphinx, 3/4
//!
//! Flying
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft 4a5ffefaeb1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudreaderSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
