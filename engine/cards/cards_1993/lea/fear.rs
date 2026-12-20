// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black
//! creatures.)
// End of the generated card header.
// Phase draft 172c506a711e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fear
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
    ])
    .card();
