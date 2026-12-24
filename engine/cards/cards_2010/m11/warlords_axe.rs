// Generated from the card store by `just card header`: notes go below the end marker.
//! Warlord's Axe {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 4c7021f3009f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarlordsAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card();
