// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora's Dambreaker {5}{U}
//! Creature — Leviathan, 5/6
//!
//! When this creature enters, proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft eaf6f0bbf2bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiorasDambreaker
    .abilities(&[when_enters(&Effect::Proliferate)])
    .card();
