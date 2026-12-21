// Generated from the card store by `just card header`: notes go below the end marker.
//! Grey Havens Navigator {2}{U}
//! Creature — Elf Pilot, 3/2
//!
//! Flash
//! When this creature enters, scry 1.
// End of the generated card header.
// Phase draft 2734307561a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreyHavensNavigator
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
