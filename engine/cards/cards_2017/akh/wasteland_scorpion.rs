// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasteland Scorpion {2}{B}
//! Creature — Scorpion, 2/2
//!
//! Deathtouch
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread dacc563e3e0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastelandScorpion
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
