// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Serpent {5}{R}
//! Creature — Elemental Serpent, 5/5
//!
//! Haste
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft a8bac431a9fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaSerpent
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
