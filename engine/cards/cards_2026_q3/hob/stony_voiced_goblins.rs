// Generated from the card store by `just card header`: notes go below the end marker.
//! Stony-Voiced Goblins {1}{B}
//! Creature — Goblin Bard, 1/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 6754c7af8a1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonyVoicedGoblins
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
