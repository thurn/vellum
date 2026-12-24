// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky-Eel School {3}{U}{U}
//! Creature — Fish, 3/3
//!
//! Flying
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 2a1a6c36e34c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyEelSchool
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
