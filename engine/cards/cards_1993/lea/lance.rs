// Generated from the card store by `just card header`: notes go below the end marker.
//! Lance {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has first strike.
// End of the generated card header.
// Provisional (unread bbbc7867586d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
