// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpha Authority {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has hexproof and can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 0e82a09f8b07, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlphaAuthority
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&blocked_by(Objects::AttachedTo, BlockedBy::AtMost(1)))
            .in_paragraph_before(),
    ])
    .card();
