// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Halberd {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has vigilance.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 64e2691c2c78, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorHalberd
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
