// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Innovator {3}{U}
//! Creature — Vedalken Artificer, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread c9d6b1a4fae4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbleInnovator
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
