// Generated from the card store by `just card header`: notes go below the end marker.
//! Cobbled Wings {2}
//! Artifact — Equipment
//!
//! Equipped creature has flying.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 4627a67c8cb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CobbledWings
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
