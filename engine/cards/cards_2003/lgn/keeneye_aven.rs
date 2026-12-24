// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeneye Aven {3}{U}
//! Creature — Bird Soldier, 2/3
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread e03f1b4f6e8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeneyeAven
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
