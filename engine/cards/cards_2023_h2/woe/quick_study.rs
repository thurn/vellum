// Generated from the card store by `just card header`: notes go below the end marker.
//! Quick Study {2}{U}
//! Instant
//!
//! Draw two cards.
// End of the generated card header.
// Phase draft b1674ee9d90c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickStudy
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
