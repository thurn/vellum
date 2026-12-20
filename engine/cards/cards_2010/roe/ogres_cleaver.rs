// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre's Cleaver {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +5/+0.
//! Equip {5}
// End of the generated card header.
// Phase draft 542a223b51df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OgresCleaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(5, 0)],
        }),
        Ability::equip(mana("{5}")),
    ])
    .card();
