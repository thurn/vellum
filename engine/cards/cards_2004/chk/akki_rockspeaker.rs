// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Rockspeaker {1}{R}
//! Creature — Goblin Shaman, 1/1
//!
//! When this creature enters, add {R}.
// End of the generated card header.
// Provisional (unread b613a87c71e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiRockspeaker
    .abilities(&[when_enters(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(1),
    ))])
    .card();
