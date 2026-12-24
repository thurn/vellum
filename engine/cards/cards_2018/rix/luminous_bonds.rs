// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminous Bonds {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
// End of the generated card header.
// Phase draft 2b107914b5b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuminousBonds
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
