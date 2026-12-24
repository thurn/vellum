// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran's Sidearm {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread cf9cb568e989, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteransSidearm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
