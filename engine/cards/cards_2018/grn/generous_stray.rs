// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Stray {2}{G}
//! Creature — Cat, 1/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 74624c145c6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenerousStray
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
