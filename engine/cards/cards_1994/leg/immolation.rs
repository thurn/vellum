// Generated from the card store by `just card header`: notes go below the end marker.
//! Immolation {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/-2.
// End of the generated card header.
// Provisional (unread ed6251cbdcbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Immolation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -2)],
        }),
    ])
    .card();
