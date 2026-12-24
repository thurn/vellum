// Generated from the card store by `just card header`: notes go below the end marker.
//! Short Sword {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread a65132e2b68b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShortSword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
