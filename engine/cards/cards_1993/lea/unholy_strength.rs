// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Strength {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1.
// End of the generated card header.
// Phase draft 59b9a1bfd3a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnholyStrength
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .card();
