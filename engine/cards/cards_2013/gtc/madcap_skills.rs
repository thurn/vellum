// Generated from the card store by `just card header`: notes go below the end marker.
//! Madcap Skills {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+0 and has menace.
// End of the generated card header.
// Provisional (unread cacfd0c3fddf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadcapSkills
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .card();
