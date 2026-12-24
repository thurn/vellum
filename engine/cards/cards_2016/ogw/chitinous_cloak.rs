// Generated from the card store by `just card header`: notes go below the end marker.
//! Chitinous Cloak {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Equip {3}
// End of the generated card header.
// Provisional (unread 3247f5825423, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChitinousCloak
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
