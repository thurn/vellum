// Generated from the card store by `just card header`: notes go below the end marker.
//! Grey Havens Navigator {2}{U}
//! Creature — Elf Pilot, 3/2
//!
//! Flash
//! When this creature enters, scry 1.
// End of the generated card header.
// Provisional (unread 2734307561a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreyHavensNavigator
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
