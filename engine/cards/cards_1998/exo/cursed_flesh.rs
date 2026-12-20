// Generated from the card store by `just card header`: notes go below the end marker.
//! Cursed Flesh {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/-1 and has fear. (It can't be blocked except by artifact creatures
//! and/or black creatures.)
// End of the generated card header.
// Phase draft 275278f75a6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CursedFlesh
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(-1, -1),
                Modification::AddKeywords(Keywords::FEAR),
            ],
        }),
    ])
    .card();
