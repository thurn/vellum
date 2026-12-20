// Generated from the card store by `just card header`: notes go below the end marker.
//! Preordain {U}
//! Sorcery
//!
//! Scry 2, then draw a card. (To scry 2, look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Phase draft c111424b9101: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Preordain
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .card();
