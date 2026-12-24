// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of the God-Pharaoh {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 688946213776, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfTheGodPharaoh
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
