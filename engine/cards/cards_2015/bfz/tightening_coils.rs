// Generated from the card store by `just card header`: notes go below the end marker.
//! Tightening Coils {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -6/-0 and loses flying.
// End of the generated card header.
// Provisional (unread 53bcafcc3a9f, rulings, ui): `just set debt` says what is left to settle.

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
