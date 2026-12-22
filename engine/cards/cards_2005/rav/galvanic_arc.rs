// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Arc {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, it deals 3 damage to any target.
//! Enchanted creature has first strike.
// End of the generated card header.
// Phase draft 4aaaa36ec3c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalvanicArc
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
