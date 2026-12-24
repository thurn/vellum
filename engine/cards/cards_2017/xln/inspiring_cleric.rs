// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Cleric {2}{W}
//! Creature — Vampire Cleric, 3/2
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread bcf6c5a63611, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringCleric
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
