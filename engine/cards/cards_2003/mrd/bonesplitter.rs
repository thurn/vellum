// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonesplitter {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Equip {1}
// End of the generated card header.
// Phase draft 1dcbc30f3b1b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bonesplitter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
