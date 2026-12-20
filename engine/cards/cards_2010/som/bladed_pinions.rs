// Generated from the card store by `just card header`: notes go below the end marker.
//! Bladed Pinions {2}
//! Artifact — Equipment
//!
//! Equipped creature has flying and first strike.
//! Equip {2}
// End of the generated card header.
// Phase draft 74cacbe6bd80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
