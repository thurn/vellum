// Generated from the card store by `just card header`: notes go below the end marker.
//! Jet Medallion {2}
//! Artifact
//!
//! Black spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 6abcc90fbef9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JetMedallion
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::BLACK),
        SpellCost::Less(1),
    ))])
    .card();
