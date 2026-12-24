// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeronaut's Wings {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has flying.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d902125ea52d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AeronautsWings
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
