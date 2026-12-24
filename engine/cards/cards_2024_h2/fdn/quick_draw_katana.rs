// Generated from the card store by `just card header`: notes go below the end marker.
//! Quick-Draw Katana {2}
//! Artifact — Equipment
//!
//! During your turn, equipped creature gets +2/+0 and has first strike. (It deals combat damage
//! before creatures without first strike.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickDrawKatana
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
