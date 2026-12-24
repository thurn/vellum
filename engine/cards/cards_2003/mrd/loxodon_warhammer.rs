// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Warhammer {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and has trample and lifelink.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 77ff7a617d3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonWarhammer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
