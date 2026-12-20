// Generated from the card store by `just card header`: notes go below the end marker.
//! Flight {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
// End of the generated card header.
// Phase draft 5c642dc7b4ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
