// Generated from the card store by `just card header`: notes go below the end marker.
//! Lance {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has first strike.
// End of the generated card header.
// Phase draft bbbc7867586d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .card();
