// Generated from the card store by `just card header`: notes go below the end marker.
//! Feebleness {1}{B}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets -2/-1.
// End of the generated card header.
// Provisional (unread d930a606ccd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Feebleness
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-2, -1)],
        }),
    ])
    .card();
