// Generated from the card store by `just card header`: notes go below the end marker.
//! Grounded {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses flying.
// End of the generated card header.
// Provisional (unread 8a1cf1891b17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grounded
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
