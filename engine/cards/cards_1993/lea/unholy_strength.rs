// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Strength {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1.
// End of the generated card header.
// Provisional (unread 59b9a1bfd3a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnholyStrength
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
    ])
    .card();
