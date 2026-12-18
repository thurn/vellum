// Generated from the card store by `just card header`: notes go below the end marker.
//! Pacifism {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pacifism
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
