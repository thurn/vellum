// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Transformation {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3.
// End of the generated card header.
// Provisional (unread ee39b7396431, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivineTransformation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();
