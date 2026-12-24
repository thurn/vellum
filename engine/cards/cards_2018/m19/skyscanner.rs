// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyscanner {3}
//! Artifact Creature — Thopter, 1/1
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread e5bfe543df85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skyscanner
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
