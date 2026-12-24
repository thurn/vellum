// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger's Longbow {1}{G}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1 and has reach.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread ed9a2f2578ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangersLongbow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
