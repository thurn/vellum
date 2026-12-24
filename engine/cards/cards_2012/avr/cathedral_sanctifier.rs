// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathedral Sanctifier {W}
//! Creature — Human Cleric, 1/1
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread fd763c55cd10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CathedralSanctifier
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
