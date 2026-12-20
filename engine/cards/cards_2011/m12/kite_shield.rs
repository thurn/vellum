// Generated from the card store by `just card header`: notes go below the end marker.
//! Kite Shield {0}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+3.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 116cb3e8f78f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiteShield
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 3)],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
