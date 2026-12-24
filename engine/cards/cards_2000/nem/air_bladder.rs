// Generated from the card store by `just card header`: notes go below the end marker.
//! Air Bladder {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Enchanted creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 8d81d2518dd8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirBladder
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::AttachedTo,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
