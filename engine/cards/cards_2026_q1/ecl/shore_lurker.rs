// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Lurker {3}{W}
//! Creature — Merfolk Scout, 3/3
//!
//! Flying
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Phase draft 422f4604bc40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShoreLurker
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&surveil(you(), 1))])
    .card();
