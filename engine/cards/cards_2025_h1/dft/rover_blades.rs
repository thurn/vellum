// Generated from the card store by `just card header`: notes go below the end marker.
//! Rover Blades {3}
//! Artifact — Equipment Vehicle, 2/2
//!
//! Double strike
//! Equipped creature has double strike.
//! Equip {4}
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn. Creatures can't be attached to other permanents.)
// End of the generated card header.
// Phase draft c49b7418b044: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoverBlades
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::crew(2),
        Ability::equip(mana("{4}")),
    ])
    .card();
