// Generated from the card store by `just card header`: notes go below the end marker.
//! Burglar Rat {1}{B}
//! Creature — Rat, 1/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurglarRat
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
