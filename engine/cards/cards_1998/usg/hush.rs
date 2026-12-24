// Generated from the card store by `just card header`: notes go below the end marker.
//! Hush {3}{G}
//! Sorcery
//!
//! Destroy all enchantments.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 34030f1a4e34, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hush
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT)))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
