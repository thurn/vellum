// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposing Vantasaur {5}{W}
//! Creature — Dinosaur, 3/6
//!
//! Vigilance
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 8f7d78e761c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImposingVantasaur
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::cycling(mana("{1}"))])
    .card();
