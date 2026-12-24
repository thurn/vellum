// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage's Row Savant {1}{U}
//! Creature — Vedalken Wizard, 2/1
//!
//! When this creature enters, scry 2.
// End of the generated card header.
// Provisional (unread e74c6a58f9a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SagesRowSavant
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
