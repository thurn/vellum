// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Filter {4}
//! Artifact
//!
//! Multicolored spells cost {2} less to cast.
// End of the generated card header.
// Provisional (unread ab7a0c2084e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasFilter
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Multicolored,
        SpellCost::Less(2),
    ))])
    .card();
