// Generated from the card store by `just card header`: notes go below the end marker.
//! Hush {3}{G}
//! Sorcery
//!
//! Destroy all enchantments.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 34030f1a4e34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hush
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT)))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
