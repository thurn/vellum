// Generated from the card store by `just card header`: notes go below the end marker.
//! Uthros Psionicist {2}{U}
//! Creature — Jellyfish Scientist, 2/4
//!
//! The second spell you cast each turn costs {2} less to cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UthrosPsionicist
    .abilities(&[Ability::rule_change(&RuleChange::nth_spell_costs(
        2,
        Players::You,
        Filter::Any,
        SpellCost::Less(2),
    ))])
    .card();
