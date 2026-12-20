// Generated from the card store by `just card header`: notes go below the end marker.
//! Clinging Darkness {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -4/-1.
// End of the generated card header.
// Phase draft 14fb3056ad20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClingingDarkness
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-4, -1)],
        }),
    ])
    .card();
