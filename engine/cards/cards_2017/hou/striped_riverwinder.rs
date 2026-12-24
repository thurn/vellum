// Generated from the card store by `just card header`: notes go below the end marker.
//! Striped Riverwinder {6}{U}
//! Creature — Serpent, 5/5
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Cycling {U} ({U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 65fb524a1913, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StripedRiverwinder
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::cycling(mana("{U}"))])
    .card();
