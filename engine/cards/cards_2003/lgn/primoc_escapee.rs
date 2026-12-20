// Generated from the card store by `just card header`: notes go below the end marker.
//! Primoc Escapee {6}{U}
//! Creature — Bird Beast, 4/4
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft c0d535aa1c4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimocEscapee
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
