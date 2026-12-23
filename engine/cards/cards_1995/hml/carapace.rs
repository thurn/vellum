// Generated from the card store by `just card header`: notes go below the end marker.
//! Carapace {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2.
//! Sacrifice this Aura: Regenerate enchanted creature.
// End of the generated card header.
// Phase draft efeb210bda6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Carapace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();
