// Generated from the card store by `just card header`: notes go below the end marker.
//! Moaning Wall {2}{B}
//! Creature — Zombie Wall, 0/5
//!
//! Defender
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 11f3cb951464, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoaningWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
