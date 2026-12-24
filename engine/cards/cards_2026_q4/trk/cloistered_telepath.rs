// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloistered Telepath {1}{U}
//! Creature — Talosian Advisor, 2/1
//!
//! Flash
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 13ec19075441, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloisteredTelepath
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
