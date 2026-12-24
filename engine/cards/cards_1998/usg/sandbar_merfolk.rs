// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandbar Merfolk {U}
//! Creature — Merfolk, 1/1
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 7cf2ad98dca6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandbarMerfolk
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
