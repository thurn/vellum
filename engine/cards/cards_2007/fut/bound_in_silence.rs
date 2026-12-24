// Generated from the card store by `just card header`: notes go below the end marker.
//! Bound in Silence {2}{W}
//! Kindred Enchantment — Rebel Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
// End of the generated card header.
// Phase draft c6aa339c2ef3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoundInSilence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
