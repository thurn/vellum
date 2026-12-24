// Generated from the card store by `just card header`: notes go below the end marker.
//! Jackhammer {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread e6477f779fc9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jackhammer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
