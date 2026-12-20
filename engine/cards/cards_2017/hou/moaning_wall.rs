// Generated from the card store by `just card header`: notes go below the end marker.
//! Moaning Wall {2}{B}
//! Creature — Zombie Wall, 0/5
//!
//! Defender
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 11f3cb951464: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoaningWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
