// Generated from the card store by `just card header`: notes go below the end marker.
//! Striped Riverwinder {6}{U}
//! Creature — Serpent, 5/5
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 65fb524a1913: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StripedRiverwinder
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::cycling(mana("{U}"))])
    .card();
