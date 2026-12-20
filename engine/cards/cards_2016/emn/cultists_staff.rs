// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultist's Staff {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 9e0ddc5f3b1c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CultistsStaff
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
