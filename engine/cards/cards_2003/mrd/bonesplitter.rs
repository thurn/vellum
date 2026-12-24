// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonesplitter {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Equip {1}
// End of the generated card header.
// Provisional (unread 1dcbc30f3b1b, rulings, ui): `just set debt` says what is left to settle.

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
