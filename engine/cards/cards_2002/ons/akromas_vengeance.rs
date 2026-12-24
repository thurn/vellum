// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma's Vengeance {4}{W}{W}
//! Sorcery
//!
//! Destroy all artifacts, creatures, and enchantments.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 5effed06446c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkromasVengeance
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ENCHANTMENT),
        ])))),
        Ability::cycling(mana("{3}")),
    ])
    .card();
