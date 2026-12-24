// Generated from the card store by `just card header`: notes go below the end marker.
//! Owl Familiar {1}{U}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread aa2c50dc4685, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OwlFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
