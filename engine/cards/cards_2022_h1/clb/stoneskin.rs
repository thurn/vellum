// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoneskin {2}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +0/+10.
// End of the generated card header.
// Provisional (unread 1da196640285, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stoneskin
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 10)],
        }),
    ])
    .card();
