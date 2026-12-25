// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Prowess {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has haste and "{T}: This creature deals 1 damage to any target."
// End of the generated card header.
// Provisional (unread 98b21e52a69c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningProwess
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
