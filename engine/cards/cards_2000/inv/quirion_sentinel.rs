// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Sentinel {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! When this creature enters, add one mana of any color.
// End of the generated card header.
// Phase draft 7fdc23b67033: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuirionSentinel
    .abilities(&[when_enters(&add_mana_of_one_color(you(), Amount::Fixed(1)))])
    .card();
