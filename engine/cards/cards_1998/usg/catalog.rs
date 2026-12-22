// Generated from the card store by `just card header`: notes go below the end marker.
//! Catalog {2}{U}
//! Instant
//!
//! Draw two cards, then discard a card.
// End of the generated card header.
// Phase draft 5cd862a86645: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Catalog
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 1)]))])
    .card();
