// Generated from the card store by `just card header`: notes go below the end marker.
//! Fishliver Oil {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature has islandwalk. (It can't be blocked as long as defending player controls an
//! Island.)
// End of the generated card header.
// Phase draft 0ec6bc02aa04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FishliverOil
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::ISLANDWALK)],
        }),
    ])
    .card();
