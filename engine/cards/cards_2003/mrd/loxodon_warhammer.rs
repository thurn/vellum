// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Warhammer {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and has trample and lifelink.
//! Equip {3}
// End of the generated card header.
// Phase draft 77ff7a617d3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonWarhammer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
