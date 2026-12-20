// Generated from the card store by `just card header`: notes go below the end marker.
//! No-Dachi {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has first strike.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 3d74d277560d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoDachi
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
