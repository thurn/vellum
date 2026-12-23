// Generated from the card store by `just card header`: notes go below the end marker.
//! Lashwhip Predator {4}{G}{G}
//! Creature — Plant Beast, 5/7
//!
//! This spell costs {2} less to cast if your opponents control three or more creatures.
//! Reach
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEY_CONTROL_THREE_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::LashwhipPredator
    .keywords(Keywords::REACH)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(2),
    ))
    .on_the_stack()
    .only_if(&THEY_CONTROL_THREE_CREATURES)])
    .card();
