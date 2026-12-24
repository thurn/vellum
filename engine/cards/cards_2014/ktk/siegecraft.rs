// Generated from the card store by `just card header`: notes go below the end marker.
//! Siegecraft {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+4.
// End of the generated card header.
// Provisional (unread 1f10b2b2ee9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Siegecraft
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 4)],
        }),
    ])
    .card();
