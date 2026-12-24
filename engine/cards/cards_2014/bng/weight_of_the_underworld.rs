// Generated from the card store by `just card header`: notes go below the end marker.
//! Weight of the Underworld {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -3/-2.
// End of the generated card header.
// Provisional (unread 1e0ad474c6ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeightOfTheUnderworld
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-3, -2)],
        }),
    ])
    .card();
