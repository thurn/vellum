// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Tether {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has defender and loses flying.
// End of the generated card header.
// Phase draft d540ad85245b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyTether
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEFENDER),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
