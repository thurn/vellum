// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Battlegear {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread afe79d188f96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokBattlegear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
