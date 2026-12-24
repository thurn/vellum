// Generated from the card store by `just card header`: notes go below the end marker.
//! Defensive Stance {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets -1/+1.
// End of the generated card header.
// Provisional (unread 4b9acf2ff362, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefensiveStance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(-1, 1)],
        }),
    ])
    .card();
