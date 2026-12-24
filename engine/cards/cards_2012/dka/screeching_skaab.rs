// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Skaab {1}{U}
//! Creature — Zombie, 2/1
//!
//! When this creature enters, mill two cards.
// End of the generated card header.
// Provisional (unread 0957f1ea8950, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingSkaab
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
