// Generated from the card store by `just card header`: notes go below the end marker.
//! Short Bow {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has reach and vigilance.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShortBow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::VIGILANCE)),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
