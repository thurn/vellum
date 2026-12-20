// Generated from the card store by `just card header`: notes go below the end marker.
//! Defensive Stance {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/+1.
// End of the generated card header.
// Phase draft 4b9acf2ff362: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefensiveStance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, 1)],
        }),
    ])
    .card();
