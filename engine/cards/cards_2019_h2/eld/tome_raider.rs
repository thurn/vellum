// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Raider {2}{U}
//! Creature — Faerie, 1/1
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread f0efcf078dd6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeRaider
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
