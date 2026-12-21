// Generated from the card store by `just card header`: notes go below the end marker.
//! Tightening Coils {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -6/-0 and loses flying.
// End of the generated card header.
// Phase draft 53bcafcc3a9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TighteningCoils
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(-6, 0),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
