// Generated from the card store by `just card header`: notes go below the end marker.
//! Grid Monitor {4}
//! Artifact Creature — Construct, 4/6
//!
//! You can't cast creature spells.
// End of the generated card header.
// Phase draft 945d20ff135c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GridMonitor
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
        when: When::Never,
    })])
    .card();
