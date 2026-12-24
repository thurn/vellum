// Generated from the card store by `just card header`: notes go below the end marker.
//! Preordain {U}
//! Sorcery
//!
//! Scry 2, then draw a card. (To scry 2, look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread c111424b9101, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Preordain
    .abilities(&[Ability::spell().effect(&sequence(&[scry(you(), 2), draw(you(), 1)]))])
    .card();
