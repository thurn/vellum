// Generated from the card store by `just card header`: notes go below the end marker.
//! Peregrine Mask {1}
//! Artifact — Equipment
//!
//! Equipped creature has defender, flying, and first strike.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 49570cc47109, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeregrineMask
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEFENDER),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
