// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorgon's Head {1}
//! Artifact — Equipment
//!
//! Equipped creature has deathtouch.
//! Equip {2}
// End of the generated card header.
// Phase draft 729e43c82113: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgonsHead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
