// Generated from the card store by `just card header`: notes go below the end marker.
//! Grounded {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature loses flying.
// End of the generated card header.
// Phase draft 8a1cf1891b17: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grounded
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::LoseKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
