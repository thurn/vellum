// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodrage Brawler {1}{R}
//! Creature — Minotaur Warrior, 4/3
//!
//! When this creature enters, discard a card.
// End of the generated card header.
// Provisional (unread ad37e426387a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodrageBrawler
    .abilities(&[when_enters(&discard(you(), 1))])
    .card();
