// Generated from the card store by `just card header`: notes go below the end marker.
//! Tireless Missionaries {4}{W}
//! Creature — Human Cleric, 2/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread 980dc5c04d21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TirelessMissionaries
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
