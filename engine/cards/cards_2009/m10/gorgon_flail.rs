// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorgon Flail {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has deathtouch. (Any amount of damage it deals to a creature is
//! enough to destroy that creature.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 8d68ecd76d24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgonFlail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
