// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Plate {3}
//! Artifact — Equipment
//!
//! Indestructible
//! Equipped creature has indestructible.
//! Equip {2}
// End of the generated card header.
// Phase draft 957fd1455a2c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelPlate
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
