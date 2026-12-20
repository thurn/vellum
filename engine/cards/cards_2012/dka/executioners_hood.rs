// Generated from the card store by `just card header`: notes go below the end marker.
//! Executioner's Hood {2}
//! Artifact — Equipment
//!
//! Equipped creature has intimidate. (This creature can't be blocked except by artifact creatures
//! and/or creatures that share a color with it.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 3ace7c01ccfe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExecutionersHood
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
