// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Motives {3}{R}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature gets +3/+0 and has first strike.
// End of the generated card header.
// Provisional (unread f92ca047a2e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulMotives
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
