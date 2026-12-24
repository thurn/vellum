// Generated from the card store by `just card header`: notes go below the end marker.
//! Honey Mammoth {4}{G}{G}
//! Creature — Elephant, 6/6
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread 3cfc1cf784a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoneyMammoth
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
