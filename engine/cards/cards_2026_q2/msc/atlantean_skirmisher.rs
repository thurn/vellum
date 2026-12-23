// Generated from the card store by `just card header`: notes go below the end marker.
//! Atlantean Skirmisher {1}{U}
//! Creature — Merfolk Rogue, 1/2
//!
//! Whenever this creature attacks, it connives. (Draw a card, then discard a card. If you discarded
//! a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Phase draft b9f64ea73937: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtlanteanSkirmisher
    .abilities(&[whenever_attacks(&connives(this()))])
    .card();
