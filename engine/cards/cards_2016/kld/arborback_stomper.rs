// Generated from the card store by `just card header`: notes go below the end marker.
//! Arborback Stomper {3}{G}{G}
//! Creature — Beast, 5/4
//!
//! Trample
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Phase draft 7162d557c294: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArborbackStomper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&gain_life(you(), 5))])
    .card();
