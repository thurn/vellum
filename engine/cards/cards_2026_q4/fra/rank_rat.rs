// Generated from the card store by `just card header`: notes go below the end marker.
//! Rank Rat {1}{B}
//! Creature — Zombie Rat, 1/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 61616b664e45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RankRat
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
