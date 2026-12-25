// Generated from the card store by `just card header`: notes go below the end marker.
//! Chariot of Victory {3}
//! Artifact — Equipment
//!
//! Equipped creature has first strike, trample, and haste.
//! Equip {1}
// End of the generated card header.
// Provisional (unread 6168a32f2d24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChariotOfVictory
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
