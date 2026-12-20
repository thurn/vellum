// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Transformation {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
// End of the generated card header.
// Phase draft ee39b7396431: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineTransformation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();
