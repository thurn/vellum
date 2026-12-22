// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermetic Study {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: This creature deals 1 damage to any target."
// End of the generated card header.
// Phase draft 98e8346f2467: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HermeticStudy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
