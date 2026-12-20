// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Axe {1}
//! Artifact — Equipment
//!
//! Indestructible (Effects that say "destroy" don't destroy this Equipment.)
//! Equipped creature gets +2/+0.
//! Equip {2}
// End of the generated card header.
// Phase draft 8b2006b3458b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelAxe
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
