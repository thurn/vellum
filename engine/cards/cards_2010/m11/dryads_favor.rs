// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad's Favor {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has forestwalk. (It can't be blocked as long as defending player controls a
//! Forest.)
// End of the generated card header.
// Phase draft 48bf3742df6b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DryadsFavor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FORESTWALK)],
        }),
    ])
    .card();
