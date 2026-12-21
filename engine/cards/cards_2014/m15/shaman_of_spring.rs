// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman of Spring {3}{G}
//! Creature — Elf Shaman, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 502b10ada069: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamanOfSpring
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
