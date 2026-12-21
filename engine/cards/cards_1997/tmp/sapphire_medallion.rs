// Generated from the card store by `just card header`: notes go below the end marker.
//! Sapphire Medallion {2}
//! Artifact
//!
//! Blue spells you cast cost {1} less to cast.
// End of the generated card header.
// Phase draft 8ab7f768c5fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SapphireMedallion
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::BLUE),
        SpellCost::Less(1),
    ))])
    .card();
