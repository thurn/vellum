// Generated from the card store by `just card header`: notes go below the end marker.
//! Enthusiastic Mechanaut {U}{R}
//! Artifact Creature — Goblin Artificer, 2/2
//!
//! Flying
//! Artifact spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 94f448313503, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnthusiasticMechanaut
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT),
        SpellCost::Less(1),
    ))])
    .card();
