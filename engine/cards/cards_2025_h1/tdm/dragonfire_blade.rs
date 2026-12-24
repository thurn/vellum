// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonfire Blade {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has hexproof from monocolored.
//! Equip {4}. This ability costs {1} less to activate for each color of the creature it targets.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonfireBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HEXPROOF_FROM_MONOCOLORED),
            ],
        }),
        Ability::equip(mana("{4}")).costs_less_by(&Amount::ColorsOf(target())),
    ])
    .card();
