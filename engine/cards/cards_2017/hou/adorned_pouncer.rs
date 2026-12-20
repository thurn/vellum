// Generated from the card store by `just card header`: notes go below the end marker.
//! Adorned Pouncer {1}{W}
//! Creature — Cat, 1/1
//!
//! Double strike
//! Eternalize {3}{W}{W} ({3}{W}{W}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Cat with no mana cost. Eternalize only as a sorcery.)
// End of the generated card header.
// Phase draft 4e6d7c8ba4c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdornedPouncer
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::eternalize(mana("{3}{W}{W}"), 0)])
    .excepts(&[ETERNALIZED])
    .card();
