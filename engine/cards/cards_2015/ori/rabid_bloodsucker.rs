// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabid Bloodsucker {4}{B}
//! Creature — Vampire, 3/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, each player loses 2 life.
// End of the generated card header.
// Phase draft d3cb7c01a82d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabidBloodsucker
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(each_player(), 2))])
    .card();
