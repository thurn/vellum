// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeneye Aven {3}{U}
//! Creature — Bird Soldier, 2/3
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft e03f1b4f6e8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeneyeAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
