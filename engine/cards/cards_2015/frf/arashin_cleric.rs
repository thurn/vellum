// Generated from the card store by `just card header`: notes go below the end marker.
//! Arashin Cleric {1}{W}
//! Creature — Human Cleric, 1/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread ea779cf7a3e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArashinCleric
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
