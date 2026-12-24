// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Inspector {3}
//! Artifact Creature — Construct, 3/2
//!
//! Artifact spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread eb3b0a060739, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundryInspector
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    ))])
    .card();
