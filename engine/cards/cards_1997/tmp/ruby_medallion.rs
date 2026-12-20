// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruby Medallion {2}
//! Artifact
//!
//! Red spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft 1ed9195bcd1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubyMedallion
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::RED),
        SpellCost::Less(1),
    ))])
    .card();
