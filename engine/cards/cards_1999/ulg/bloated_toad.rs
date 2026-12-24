// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloated Toad {2}{G}
//! Creature — Frog, 2/2
//!
//! Protection from blue
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft b57f5994727f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloatedToad
    .abilities(&[
        Ability::cycling(mana("{2}")),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLUE,
            ))],
        }),
    ])
    .card();
