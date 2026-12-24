// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverskin Armor {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and is an artifact in addition to its other types.
//! Equip {2}
// End of the generated card header.
// Provisional (unread cfb41e9fe276, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverskinArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddTypes(Types::ARTIFACT),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
