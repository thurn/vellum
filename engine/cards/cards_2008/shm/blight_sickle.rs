// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Sickle {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has wither. (It deals damage to creatures in the form of -1/-1
//! counters.)
//! Equip {2}
// End of the generated card header.
// Phase draft 69f55da7734a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightSickle
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::WITHER),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
