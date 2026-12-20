// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposing Visage {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has menace. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft f1ef6b2b14d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImposingVisage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();
