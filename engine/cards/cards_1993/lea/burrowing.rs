// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrowing {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has mountainwalk. (It can't be blocked as long as defending player controls a
//! Mountain.)
// End of the generated card header.
// Phase draft d87e7b2c791a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Burrowing
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
        }),
    ])
    .card();
