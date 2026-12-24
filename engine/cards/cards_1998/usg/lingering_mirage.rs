// Generated from the card store by `just card header`: notes go below the end marker.
//! Lingering Mirage {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is an Island.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 2a60ac278e7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LingeringMirage
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
