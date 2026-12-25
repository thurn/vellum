// Generated from the card store by `just card header`: notes go below the end marker.
//! Protective Bubble {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked and has shroud. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread 13e2292abdd9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProtectiveBubble
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        })
        .in_paragraph_before(),
    ])
    .card();
