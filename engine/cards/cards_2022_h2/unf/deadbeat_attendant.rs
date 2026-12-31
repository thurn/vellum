// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadbeat Attendant {1}{B}
//! Creature — Vampire Employee, 1/1
//!
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadbeatAttendant
    .abilities(&[when_enters(&open_attractions(you(), 1))])
    .card();
