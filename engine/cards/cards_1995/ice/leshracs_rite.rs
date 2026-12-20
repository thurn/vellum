// Generated from the card store by `just card header`: notes go below the end marker.
//! Leshrac's Rite {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has swampwalk. (It can't be blocked as long as defending player controls a
//! Swamp.)
// End of the generated card header.
// Phase draft c475e674eb19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeshracsRite
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SWAMPWALK)],
        }),
    ])
    .card();
