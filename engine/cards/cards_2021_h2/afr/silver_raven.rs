// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Raven {U}
//! Artifact Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, scry 1. (Look at the top card of your library. You may put that card
//! on the bottom.)
// End of the generated card header.
// Phase draft 73a1237b69f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverRaven
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
