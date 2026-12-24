// Generated from the card store by `just card header`: notes go below the end marker.
//! Greatsword {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 9a74d5552ce6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Greatsword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
