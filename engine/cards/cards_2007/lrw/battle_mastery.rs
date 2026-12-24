// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Mastery {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has double strike. (It deals both first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (unread 2714c4e26ab4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleMastery
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
    ])
    .card();
