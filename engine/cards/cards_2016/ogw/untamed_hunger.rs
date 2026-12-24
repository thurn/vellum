// Generated from the card store by `just card header`: notes go below the end marker.
//! Untamed Hunger {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1 and has menace. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (unread 481cb6a71d19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UntamedHunger
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .card();
