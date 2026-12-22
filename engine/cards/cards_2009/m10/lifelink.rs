// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifelink {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has lifelink. (Damage dealt by the creature also causes its controller to
//! gain that much life.)
// End of the generated card header.
// Phase draft 30e03b7d58d5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifelink
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .card();
