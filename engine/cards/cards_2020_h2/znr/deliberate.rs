// Generated from the card store by `just card header`: notes go below the end marker.
//! Deliberate {1}{U}
//! Instant
//!
//! Scry 2, then draw a card.
// End of the generated card header.
// Provisional (unread cef73419feb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deliberate
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .card();
