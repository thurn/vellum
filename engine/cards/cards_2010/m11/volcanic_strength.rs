// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Strength {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has mountainwalk. (It can't be blocked as long as defending
//! player controls a Mountain.)
// End of the generated card header.
// Provisional (unread e610cb5eab65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicStrength
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MOUNTAINWALK),
            ],
        }),
    ])
    .card();
