// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Visitation {3}{R}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has haste.
// End of the generated card header.
// Phase draft 1768abacea2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalVisitation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .card();
