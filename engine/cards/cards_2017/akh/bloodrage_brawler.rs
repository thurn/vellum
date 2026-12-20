// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodrage Brawler {1}{R}
//! Creature — Minotaur Warrior, 4/3
//!
//! When this creature enters, discard a card.
// End of the generated card header.
// Phase draft ad37e426387a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodrageBrawler
    .abilities(&[when_enters(&discard(you(), 1))])
    .card();
