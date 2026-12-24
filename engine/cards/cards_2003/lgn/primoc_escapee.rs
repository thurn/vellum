// Generated from the card store by `just card header`: notes go below the end marker.
//! Primoc Escapee {6}{U}
//! Creature — Bird Beast, 4/4
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c0d535aa1c4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimocEscapee
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
