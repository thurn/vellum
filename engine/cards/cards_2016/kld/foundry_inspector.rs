// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Inspector {3}
//! Artifact Creature — Construct, 3/2
//!
//! Artifact spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft eb3b0a060739: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundryInspector
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    ))])
    .card();
