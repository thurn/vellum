// Generated from the card store by `just card header`: notes go below the end marker.
//! Macetail Hystrodon {6}{R}
//! Creature — Beast, 4/4
//!
//! First strike, haste
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft bc1ebe4f861d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MacetailHystrodon
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::cycling(mana("{3}"))])
    .card();
