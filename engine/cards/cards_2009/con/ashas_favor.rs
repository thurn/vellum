// Generated from the card store by `just card header`: notes go below the end marker.
//! Asha's Favor {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying, first strike, and vigilance.
// End of the generated card header.
// Provisional (unread df0bb6a22267, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshasFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::VIGILANCE),
            )],
        }),
    ])
    .card();
