// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusty Machete {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 58720db30caa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustyMachete
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
