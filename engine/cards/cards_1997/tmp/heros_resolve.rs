// Generated from the card store by `just card header`: notes go below the end marker.
//! Hero's Resolve {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+5.
// End of the generated card header.
// Provisional (unread b1b06b8597ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HerosResolve
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 5)],
        }),
    ])
    .card();
