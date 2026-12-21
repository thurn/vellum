// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandbar Merfolk {U}
//! Creature — Merfolk, 1/1
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 7cf2ad98dca6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandbarMerfolk
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
