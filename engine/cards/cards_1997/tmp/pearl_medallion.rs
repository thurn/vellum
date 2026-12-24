// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearl Medallion {2}
//! Artifact
//!
//! White spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 581f781bcf07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PearlMedallion
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Colors(Colors::WHITE),
        SpellCost::Less(1),
    ))])
    .card();
