// Generated from the card store by `just card header`: notes go below the end marker.
//! Maggot Therapy {2}{B}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +2/-2.
// End of the generated card header.
// Provisional (unread e07ee2e6d156, rulings, ui): `just set debt` says what is left to settle.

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
