// Generated from the card store by `just card header`: notes go below the end marker.
//! Atlantean Skirmisher {1}{U}
//! Creature — Merfolk Rogue, 1/2
//!
//! Whenever this creature attacks, it connives. (Draw a card, then discard a card. If you discarded
//! a nonland card, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread b9f64ea73937, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtlanteanSkirmisher
    .abilities(&[whenever_attacks(&connives(this()))])
    .card();
