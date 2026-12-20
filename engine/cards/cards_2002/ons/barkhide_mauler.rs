// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkhide Mauler {4}{G}
//! Creature — Beast, 4/4
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 0b3d2ea34c63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkhideMauler
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
