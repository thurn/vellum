// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora's Dambreaker {5}{U}
//! Creature — Leviathan, 5/6
//!
//! When this creature enters, proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread eaf6f0bbf2bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiorasDambreaker
    .abilities(&[when_enters(&Effect::Proliferate)])
    .card();
