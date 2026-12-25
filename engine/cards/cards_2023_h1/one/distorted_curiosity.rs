// Generated from the card store by `just card header`: notes go below the end marker.
//! Distorted Curiosity {2}{U}
//! Sorcery
//!
//! Corrupted — This spell costs {2} less to cast if an opponent has three or more poison counters.
//! Draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::DistortedCuriosity
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&CORRUPTED),
        Ability::spell().effect(&draw(you(), 2)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Corrupted")])
    .card();
