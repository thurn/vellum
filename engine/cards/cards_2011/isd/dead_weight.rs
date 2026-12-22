// Generated from the card store by `just card header`: notes go below the end marker.
//! Dead Weight {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -2/-2.
// End of the generated card header.
// Phase draft b2968bc9ab02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadWeight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-2, -2)],
        }),
    ])
    .card();
