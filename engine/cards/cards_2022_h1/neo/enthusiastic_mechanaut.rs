// Generated from the card store by `just card header`: notes go below the end marker.
//! Enthusiastic Mechanaut {U}{R}
//! Artifact Creature — Goblin Artificer, 2/2
//!
//! Flying
//! Artifact spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft 94f448313503: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnthusiasticMechanaut
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    ))])
    .card();
