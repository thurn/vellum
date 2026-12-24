// Generated from the card store by `just card header`: notes go below the end marker.
//! Highspire Bell-Ringer {2}{U}
//! Creature — Djinn Monk, 1/4
//!
//! Flying
//! The second spell you cast each turn costs {1} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighspireBellRinger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::nth_spell_costs(
        2,
        Players::You,
        Filter::Any,
        SpellCost::Less(1),
    ))])
    .card();
