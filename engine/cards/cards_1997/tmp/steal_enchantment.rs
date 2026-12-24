// Generated from the card store by `just card header`: notes go below the end marker.
//! Steal Enchantment {U}{U}
//! Enchantment — Aura
//!
//! Enchant enchantment
//! You control enchanted enchantment.
// End of the generated card header.
// Provisional (unread 9dfa5dc6303f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StealEnchantment
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
