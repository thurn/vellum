// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Drake {3}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread dad21a3b5470, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingDrake
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
