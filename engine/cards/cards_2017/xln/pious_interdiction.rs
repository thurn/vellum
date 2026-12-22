// Generated from the card store by `just card header`: notes go below the end marker.
//! Pious Interdiction {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, you gain 2 life.
//! Enchanted creature can't attack or block.
// End of the generated card header.
// Phase draft b58cb5e2886f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiousInterdiction
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&gain_life(you(), 2)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .card();
