// Generated from the card store by `just card header`: notes go below the end marker.
//! Guard Duty {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has defender.
// End of the generated card header.
// Phase draft 97108615bce9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
