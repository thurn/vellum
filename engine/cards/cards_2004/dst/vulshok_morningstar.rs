// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Morningstar {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 07bf4ae4c765: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokMorningstar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
