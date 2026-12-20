// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Warrior {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has vigilance.
// End of the generated card header.
// Phase draft 1c0a0fab2646: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalWarrior
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
    ])
    .card();
