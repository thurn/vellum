// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandbar Serpent {4}{U}
//! Creature — Serpent, 3/4
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c6e60779bda3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandbarSerpent
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
