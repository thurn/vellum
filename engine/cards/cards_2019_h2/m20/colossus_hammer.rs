// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossus Hammer {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +10/+10 and loses flying.
//! Equip {8} ({8}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft acc0557994c4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossusHammer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(10, 10),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{8}")),
    ])
    .card();
