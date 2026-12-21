// Generated from the card store by `just card header`: notes go below the end marker.
//! Warlord's Axe {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 4c7021f3009f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarlordsAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
