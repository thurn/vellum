// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Halberd {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has vigilance.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 64e2691c2c78: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorHalberd
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
