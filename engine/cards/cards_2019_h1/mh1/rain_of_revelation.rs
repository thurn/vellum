// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Revelation {3}{U}
//! Instant
//!
//! Draw three cards, then discard a card.
// End of the generated card header.
// Phase draft 50f61af33519: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)]))])
    .card();
