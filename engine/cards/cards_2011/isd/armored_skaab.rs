// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Skaab {2}{U}
//! Creature — Zombie Warrior, 1/4
//!
//! When this creature enters, mill four cards.
// End of the generated card header.
// Phase draft fc198db73a48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredSkaab
    .abilities(&[when_enters(&mill(you(), 4))])
    .card();
