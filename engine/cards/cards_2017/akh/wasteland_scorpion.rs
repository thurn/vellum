// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasteland Scorpion {2}{B}
//! Creature — Scorpion, 2/2
//!
//! Deathtouch
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft dacc563e3e0b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastelandScorpion
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
