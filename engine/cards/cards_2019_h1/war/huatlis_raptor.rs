// Generated from the card store by `just card header`: notes go below the end marker.
//! Huatli's Raptor {G}{W}
//! Creature — Dinosaur, 2/3
//!
//! Vigilance
//! When this creature enters, proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft e632a41e3f0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuatlisRaptor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&Effect::Proliferate)])
    .card();
