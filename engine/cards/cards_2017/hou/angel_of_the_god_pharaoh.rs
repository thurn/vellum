// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of the God-Pharaoh {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 688946213776: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfTheGodPharaoh
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
