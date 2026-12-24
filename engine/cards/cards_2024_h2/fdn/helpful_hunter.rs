// Generated from the card store by `just card header`: notes go below the end marker.
//! Helpful Hunter {1}{W}
//! Creature — Cat, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 0d6d5001a247, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelpfulHunter
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
