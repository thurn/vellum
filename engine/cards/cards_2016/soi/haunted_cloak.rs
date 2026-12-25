// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Cloak {3}
//! Artifact — Equipment
//!
//! Equipped creature has vigilance, trample, and haste.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread cc234232af41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedCloak
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
