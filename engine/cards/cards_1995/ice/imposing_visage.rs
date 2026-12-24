// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposing Visage {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has menace. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread f1ef6b2b14d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImposingVisage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();
