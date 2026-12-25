// Generated from the card store by `just card header`: notes go below the end marker.
//! Amorphous Axe {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and is every creature type.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread fdafa9fc0084, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmorphousAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddEveryCreatureType,
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
