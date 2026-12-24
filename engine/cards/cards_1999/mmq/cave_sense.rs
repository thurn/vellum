// Generated from the card store by `just card header`: notes go below the end marker.
//! Cave Sense {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has mountainwalk. (It can't be blocked as long as defending
//! player controls a Mountain.)
// End of the generated card header.
// Provisional (unread 1757910c1c8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaveSense
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MOUNTAINWALK),
            ],
        }),
    ])
    .card();
