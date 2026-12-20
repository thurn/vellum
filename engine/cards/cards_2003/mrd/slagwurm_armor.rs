// Generated from the card store by `just card header`: notes go below the end marker.
//! Slagwurm Armor {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+6.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 6462b0800465: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlagwurmArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 6)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
