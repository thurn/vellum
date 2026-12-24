// Generated from the card store by `just card header`: notes go below the end marker.
//! Buoyancy {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature has flying.
// End of the generated card header.
// Provisional (unread 42d9189f4c5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Buoyancy
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
