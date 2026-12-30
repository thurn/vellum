// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentry Bot {4}{W}
//! Artifact Creature — Robot, 2/5
//!
//! Flash
//! This spell costs {1} less to cast for each creature attacking you.
//! When this creature enters, you get {E} for each creature attacking you.
//! At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter
//! on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_ATTACKING_YOU: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AttackingPlayer(&Players::You),
])));

pub static CARD: CardDef = Printed::SentryBot
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&CREATURES_ATTACKING_YOU))
            .on_the_stack(),
        when_enters(&Effect::AddPlayerCounters {
            player: you(),
            kind: CounterKind::Energy,
            count: CREATURES_ATTACKING_YOU,
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCounters(CounterKind::Energy, 3)],
                    ),
                ),
                if_then(
                    if_you_do(),
                    &add_counters(
                        permanents(creature_you_control()),
                        CounterKind::PlusOne,
                        1,
                    ),
                ),
            ]),
        ),
    ])
    .card();
