// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Avacyn {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2 and has hexproof. (It can't be the target of spells or abilities
//! your opponents control.)
//! Equip {3}
// End of the generated card header.
// Provisional (unread 42a75b622ef8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskOfAvacyn
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::HEXPROOF),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
