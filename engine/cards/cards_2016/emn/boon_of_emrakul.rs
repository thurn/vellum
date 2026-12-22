// Generated from the card store by `just card header`: notes go below the end marker.
//! Boon of Emrakul {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/-3.
// End of the generated card header.
// Phase draft e4b7dbc0373d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoonOfEmrakul
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, -3)],
        }),
    ])
    .card();
