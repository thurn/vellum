// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Inspector {3}{U}
//! Creature — Bird Rogue, 2/3
//!
//! Flying
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft 160c7d78cb2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoInspector
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&connives(this()))])
    .card();
