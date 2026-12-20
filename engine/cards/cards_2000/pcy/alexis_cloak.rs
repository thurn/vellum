// Generated from the card store by `just card header`: notes go below the end marker.
//! Alexi's Cloak {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature has shroud. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Phase draft 2e742acec6c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlexisCloak
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
