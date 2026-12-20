// Generated from the card store by `just card header`: notes go below the end marker.
//! Chitinous Cloak {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has menace. (It can't be blocked except by two or more
//! creatures.)
//! Equip {3}
// End of the generated card header.
// Phase draft 3247f5825423: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
