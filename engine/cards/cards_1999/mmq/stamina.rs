// Generated from the card store by `just card header`: notes go below the end marker.
//! Stamina {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has vigilance.
//! Sacrifice this Aura: Regenerate enchanted creature.
// End of the generated card header.
// Phase draft cfb6bb2b80ac: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stamina
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
