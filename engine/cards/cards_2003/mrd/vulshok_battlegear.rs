// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Battlegear {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft afe79d188f96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokBattlegear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
