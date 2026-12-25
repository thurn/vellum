// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira's Familiar {4}
//! Artifact Creature — Bird, 2/2
//!
//! Flying
//! Historic spells you cast cost {1} less to cast. (Artifacts, legendaries, and Sagas are
//! historic.)
// End of the generated card header.
// Provisional (unread 2417dd6d717a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhoirasFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Historic,
        SpellCost::Less(1),
    ))])
    .card();
