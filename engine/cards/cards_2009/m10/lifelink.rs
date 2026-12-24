// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifelink {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has lifelink. (Damage dealt by the creature also causes its controller to
//! gain that much life.)
// End of the generated card header.
// Provisional (unread 30e03b7d58d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifelink
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .card();
