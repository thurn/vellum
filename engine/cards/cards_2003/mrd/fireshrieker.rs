// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireshrieker {3}
//! Artifact — Equipment
//!
//! Equipped creature has double strike. (It deals both first-strike and regular combat damage.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 8952cc67f689: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fireshrieker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
