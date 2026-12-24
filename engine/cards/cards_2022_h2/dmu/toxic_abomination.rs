// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Abomination {1}{B}
//! Creature — Phyrexian Zombie, 3/2
//!
//! When this creature enters, you lose 2 life.
// End of the generated card header.
// Provisional (unread 6161f5718541, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicAbomination
    .abilities(&[when_enters(&lose_life(you(), 2))])
    .card();
