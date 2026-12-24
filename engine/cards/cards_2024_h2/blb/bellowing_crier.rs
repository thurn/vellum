// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Crier {1}{U}
//! Creature — Frog Advisor, 2/1
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 9310675840e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellowingCrier
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
