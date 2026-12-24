// Generated from the card store by `just card header`: notes go below the end marker.
//! Guard Duty {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has defender.
// End of the generated card header.
// Provisional (unread 97108615bce9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardDuty
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEFENDER)],
        }),
    ])
    .card();
