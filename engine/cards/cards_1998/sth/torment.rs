// Generated from the card store by `just card header`: notes go below the end marker.
//! Torment {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -3/-0.
// End of the generated card header.
// Phase draft 091e503ea26b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Torment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, 0)],
        }),
    ])
    .card();
