// Generated from the card store by `just card header`: notes go below the end marker.
//! Yoked Plowbeast {5}{W}{W}
//! Creature — Beast, 5/5
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 2142ffd21ddf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YokedPlowbeast
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
