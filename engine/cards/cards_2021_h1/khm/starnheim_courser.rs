// Generated from the card store by `just card header`: notes go below the end marker.
//! Starnheim Courser {2}{W}
//! Creature — Pegasus, 2/2
//!
//! Flying
//! Artifact and enchantment spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread b0096b9c509e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarnheimCourser
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
        SpellCost::Less(1),
    ))])
    .card();
