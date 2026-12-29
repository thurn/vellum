// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaster Hulk {6}{R}{R}
//! Artifact Creature — Pirate, 8/8
//!
//! This spell costs {1} less to cast for each {E} (energy counter) you've paid or lost this turn.
//! Haste
//! Whenever this creature attacks, you get {E}{E}, then you may pay eight {E}. When you do, this
//! creature deals 8 damage divided as you choose among up to eight targets.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlasterHulk
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
            Players::You,
            Tally::EnergyPaidOrLost,
            Span::ThisTurn,
        )))
        .on_the_stack(),
        whenever_attacks(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 2),
            may_pay_cost(
                you(),
                Cost::part(&CostPart::PayCounters(CounterKind::Energy, 8)),
            ),
            reflexive(if_you_do(), 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target().range(0, 8))
            .effect(&deal_divided(8)),
    ])
    .card();
