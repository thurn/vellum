// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Cerodon {5}{R}
//! Creature — Beast, 6/4
//!
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft fc4d91b96548: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertCerodon
    .abilities(&[Ability::cycling(mana("{R}"))])
    .card();
