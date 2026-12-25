// Generated from the card store by `just card header`: notes go below the end marker.
//! Runed Stalactite {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and is every creature type.
//! Equip {2}
// End of the generated card header.
// Provisional (unread a0591efe8628, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunedStalactite
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddEveryCreatureType,
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
