// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Slipper {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has haste.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 1f9a5024ed8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalSlipper
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
