// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak of the Bat {2}
//! Artifact — Equipment
//!
//! Equipped creature has flying and haste.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft d1bfc0e49d28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloakOfTheBat
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::HASTE),
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
