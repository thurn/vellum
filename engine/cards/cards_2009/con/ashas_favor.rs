// Generated from the card store by `just card header`: notes go below the end marker.
//! Asha's Favor {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying, first strike, and vigilance.
// End of the generated card header.
// Phase draft df0bb6a22267: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshasFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING
                    .union(Keywords::FIRST_STRIKE)
                    .union(Keywords::VIGILANCE),
            )],
        }),
    ])
    .card();
