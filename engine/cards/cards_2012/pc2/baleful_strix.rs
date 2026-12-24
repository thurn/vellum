// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Strix {U}{B}
//! Artifact Creature — Bird, 1/1
//!
//! Flying, deathtouch
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 2aeb2f64d5b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefulStrix
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
