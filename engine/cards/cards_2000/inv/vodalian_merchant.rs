// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Merchant {1}{U}
//! Creature — Merfolk, 1/2
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread a0a17d821224, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianMerchant
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
