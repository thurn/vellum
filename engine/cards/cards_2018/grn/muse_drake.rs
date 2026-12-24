// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Drake {3}{U}
//! Creature — Drake, 1/3
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 290df9ab2850, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuseDrake
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
