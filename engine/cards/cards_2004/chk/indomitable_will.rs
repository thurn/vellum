// Generated from the card store by `just card header`: notes go below the end marker.
//! Indomitable Will {1}{W}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature gets +1/+2.
// End of the generated card header.
// Phase draft 4159edc75a93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndomitableWill
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
    ])
    .card();
