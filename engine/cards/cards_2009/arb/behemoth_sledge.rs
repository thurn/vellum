// Generated from the card store by `just card header`: notes go below the end marker.
//! Behemoth Sledge {1}{G}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has trample and lifelink.
//! Equip {3}
// End of the generated card header.
// Phase draft 2c8c7f9d147c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BehemothSledge
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
