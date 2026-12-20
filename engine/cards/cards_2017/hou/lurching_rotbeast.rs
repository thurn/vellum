// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurching Rotbeast {3}{B}
//! Creature — Zombie Beast, 4/2
//!
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft f77ff6616182: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurchingRotbeast
    .abilities(&[Ability::cycling(mana("{B}"))])
    .card();
