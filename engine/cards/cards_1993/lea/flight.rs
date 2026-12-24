// Generated from the card store by `just card header`: notes go below the end marker.
//! Flight {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
// End of the generated card header.
// Provisional (unread 5c642dc7b4ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
