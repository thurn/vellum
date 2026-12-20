// Generated from the card store by `just card header`: notes go below the end marker.
//! Lingering Mirage {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land is an Island.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 2a60ac278e7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
