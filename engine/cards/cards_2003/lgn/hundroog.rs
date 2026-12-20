// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundroog {6}{G}
//! Creature — Beast, 4/7
//!
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 7d4296c933c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hundroog
    .abilities(&[Ability::cycling(mana("{3}"))])
    .card();
