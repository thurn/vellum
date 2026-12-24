// Generated from the card store by `just card header`: notes go below the end marker.
//! Temple Acolyte {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread f0588d2df3db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempleAcolyte
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
