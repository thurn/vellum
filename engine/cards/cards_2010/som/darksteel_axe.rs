// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Axe {1}
//! Artifact — Equipment
//!
//! Indestructible (Effects that say "destroy" don't destroy this Equipment.)
//! Equipped creature gets +2/+0.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 8b2006b3458b, rulings, ui): `just set debt` says what is left to settle.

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
