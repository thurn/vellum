// Generated from the card store by `just card header`: notes go below the end marker.
//! Prying Eyes {4}{U}{U}
//! Instant
//!
//! Draw four cards, then discard two cards.
// End of the generated card header.
// Phase draft 0516396c255b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PryingEyes
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 4), discard(you(), 2)]))])
    .card();
