// Generated from the card store by `just card header`: notes go below the end marker.
//! Lone Missionary {1}{W}
//! Creature — Kor Monk, 2/1
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread f56651904d36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoneMissionary
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
