// Generated from the card store by `just card header`: notes go below the end marker.
//! Lone Missionary {1}{W}
//! Creature — Kor Monk, 2/1
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft f56651904d36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoneMissionary
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
