// Generated from the card store by `just card header`: notes go below the end marker.
//! Robe of Mirrors {U}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature has shroud. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Phase draft 03386d7649d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RobeOfMirrors
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .card();
