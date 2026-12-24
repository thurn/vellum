// Generated from the card store by `just card header`: notes go below the end marker.
//! Torment {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -3/-0.
// End of the generated card header.
// Provisional (unread 091e503ea26b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Torment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, 0)],
        }),
    ])
    .card();
