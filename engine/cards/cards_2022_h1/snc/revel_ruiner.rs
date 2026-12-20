// Generated from the card store by `just card header`: notes go below the end marker.
//! Revel Ruiner {3}{B}
//! Creature — Octopus Rogue, 3/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft d7a72a19b79d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevelRuiner
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&connives(this()))])
    .card();
