// Generated from the card store by `just card header`: notes go below the end marker.
//! Mossbeard Ancient {5}{G}{G}
//! Creature — Treefolk, 7/7
//!
//! Trample
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Phase draft 8c1fbb168d42: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MossbeardAncient
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&gain_life(you(), 5))])
    .card();
