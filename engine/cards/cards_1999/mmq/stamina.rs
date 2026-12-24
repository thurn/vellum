// Generated from the card store by `just card header`: notes go below the end marker.
//! Stamina {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has vigilance.
//! Sacrifice this Aura: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (unread cfb6bb2b80ac, rulings, ui): `just set debt` says what is left to settle.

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
