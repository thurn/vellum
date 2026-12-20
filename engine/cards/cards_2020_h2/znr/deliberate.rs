// Generated from the card store by `just card header`: notes go below the end marker.
//! Deliberate {1}{U}
//! Instant
//!
//! Scry 2, then draw a card.
// End of the generated card header.
// Phase draft cef73419feb0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deliberate
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .card();
