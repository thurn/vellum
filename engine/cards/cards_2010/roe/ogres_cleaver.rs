// Generated from the card store by `just card header`: notes go below the end marker.
//! Ogre's Cleaver {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +5/+0.
//! Equip {5}
// End of the generated card header.
// Provisional (unread 542a223b51df, rulings, ui): `just set debt` says what is left to settle.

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
