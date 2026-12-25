// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Visionary {2}{U}
//! Creature — Vedalken Wizard, 2/2
//!
//! When this creature enters, draw a card, then scry 2.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumVisionary
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), scry(you(), 2)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
