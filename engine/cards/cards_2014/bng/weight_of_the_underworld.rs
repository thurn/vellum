// Generated from the card store by `just card header`: notes go below the end marker.
//! Weight of the Underworld {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -3/-2.
// End of the generated card header.
// Phase draft 1e0ad474c6ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeightOfTheUnderworld
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, -2)],
        }),
    ])
    .card();
