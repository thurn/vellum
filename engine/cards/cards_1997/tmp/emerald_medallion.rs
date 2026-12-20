// Generated from the card store by `just card header`: notes go below the end marker.
//! Emerald Medallion {2}
//! Artifact
//!
//! Green spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft 984671443f0a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmeraldMedallion
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::GREEN),
        SpellCost::Less(1),
    ))])
    .card();
