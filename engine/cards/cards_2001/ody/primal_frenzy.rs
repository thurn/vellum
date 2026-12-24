// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Frenzy {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has trample.
// End of the generated card header.
// Provisional (unread 2afdf2659e5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalFrenzy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
