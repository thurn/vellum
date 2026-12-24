// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposing Vantasaur {5}{W}
//! Creature — Dinosaur, 3/6
//!
//! Vigilance
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 8f7d78e761c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImposingVantasaur
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::cycling(mana("{1}"))])
    .card();
