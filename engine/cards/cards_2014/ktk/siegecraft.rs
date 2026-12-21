// Generated from the card store by `just card header`: notes go below the end marker.
//! Siegecraft {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+4.
// End of the generated card header.
// Phase draft 1f10b2b2ee9e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Siegecraft
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 4)],
        }),
    ])
    .card();
