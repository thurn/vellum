// Generated from the card store by `just card header`: notes go below the end marker.
//! Accorder's Shield {0}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3 and has vigilance. (Attacking doesn't cause it to tap.)
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 56674f2c1b91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AccordersShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 3),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
