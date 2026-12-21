// Generated from the card store by `just card header`: notes go below the end marker.
//! Spidersilk Net {0}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+2 and has reach. (It can block creatures with flying.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft d267f413162d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpidersilkNet
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
