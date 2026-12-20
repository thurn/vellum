// Generated from the card store by `just card header`: notes go below the end marker.
//! Diplomatic Immunity {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Shroud (A permanent with shroud can't be the target of spells or abilities.)
//! Enchanted creature has shroud.
// End of the generated card header.
// Phase draft c1f425abcc2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiplomaticImmunity
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
