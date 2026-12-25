// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Calendar {5}
//! Artifact
//!
//! Spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 3c447a81f2c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneCalendar
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(1),
    ))])
    .card();
