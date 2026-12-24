// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx Mindbreaker {5}{U}{U}
//! Creature — Sphinx, 6/6
//!
//! Flying
//! When this creature enters, each opponent mills ten cards.
// End of the generated card header.
// Provisional (unread e28ea65eb404, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxMindbreaker
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&mill(each_opponent(), 10))])
    .card();
