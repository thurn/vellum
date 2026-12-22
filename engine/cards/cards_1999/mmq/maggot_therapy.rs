// Generated from the card store by `just card header`: notes go below the end marker.
//! Maggot Therapy {2}{B}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +2/-2.
// End of the generated card header.
// Phase draft e07ee2e6d156: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaggotTherapy
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -2)],
        }),
    ])
    .card();
