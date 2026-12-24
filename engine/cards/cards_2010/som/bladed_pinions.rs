// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladed Pinions {2}
//! Artifact — Equipment
//!
//! Equipped creature has flying and first strike.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 74cacbe6bd80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladedPinions
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::FIRST_STRIKE),
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
