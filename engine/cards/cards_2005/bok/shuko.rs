// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuko {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Equip {0} ({0}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 5ddcee3a5b48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shuko
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(ManaCost::NONE),
    ])
    .card();
