// Generated from the card store by `just card header`: notes go below the end marker.
//! Web {G}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature gets +0/+2 and has reach. (It can block creatures with flying.)
// End of the generated card header.
// Phase draft cbe8ae9e906d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Web
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
    ])
    .card();
