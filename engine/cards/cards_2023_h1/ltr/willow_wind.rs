// Generated from the card store by `just card header`: notes go below the end marker.
//! Willow-Wind {4}{U}
//! Creature — Elemental, 3/4
//!
//! Flying
//! When this creature enters, scry 2.
// End of the generated card header.
// Provisional (unread 929e3f3fe2e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillowWind
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
