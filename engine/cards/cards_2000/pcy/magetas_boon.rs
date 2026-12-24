// Generated from the card store by `just card header`: notes go below the end marker.
//! Mageta's Boon {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+2.
// End of the generated card header.
// Provisional (unread 1e39ecb81756, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagetasBoon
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
