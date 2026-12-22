// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Golem {3}
//! Artifact Creature — Golem, 3/4
//!
//! You can't cast creature spells.
// End of the generated card header.
// Phase draft d604ffd0b6cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelGolem
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
        when: When::Never,
    })])
    .card();
