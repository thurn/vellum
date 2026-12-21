// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtflare {3}{U}{R}
//! Instant
//!
//! Draw four cards, then discard two cards.
// End of the generated card header.
// Phase draft 1a634f8247bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtflare
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 4), discard(you(), 2)]))])
    .card();
