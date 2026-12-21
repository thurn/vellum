// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverskin Armor {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and is an artifact in addition to its other types.
//! Equip {2}
// End of the generated card header.
// Phase draft cfb41e9fe276: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
