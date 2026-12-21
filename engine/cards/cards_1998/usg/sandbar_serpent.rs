// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandbar Serpent {4}{U}
//! Creature — Serpent, 3/4
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft c6e60779bda3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandbarSerpent
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
