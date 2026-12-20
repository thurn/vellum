// Generated from the card store by `just card header`: notes go below the end marker.
//! Cave Sense {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has mountainwalk. (It can't be blocked as long as defending
//! player controls a Mountain.)
// End of the generated card header.
// Phase draft 1757910c1c8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaveSense
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MOUNTAINWALK),
            ],
        }),
    ])
    .card();
