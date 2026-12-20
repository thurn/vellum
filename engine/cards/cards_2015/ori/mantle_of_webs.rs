// Generated from the card store by `just card header`: notes go below the end marker.
//! Mantle of Webs {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3 and has reach. (It can block creatures with flying.)
// End of the generated card header.
// Phase draft 9b8e5b4007c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MantleOfWebs
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
    ])
    .card();
