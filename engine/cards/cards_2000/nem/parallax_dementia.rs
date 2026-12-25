// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallax Dementia {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Fading 1 (This enchantment enters with one fade counter on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! Enchanted creature gets +3/+2.
//! When this Aura leaves the battlefield, destroy enchanted creature. That creature can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread a917027ba4ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParallaxDementia
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::fading(1),
        Ability::fading_upkeep(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 2)],
        }),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&destroy_without_regeneration(Objects::AttachedTo)),
    ])
    .wordings(&[Wording::of(4).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();
