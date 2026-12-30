// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgotten Ancient {3}{G}
//! Creature — Elemental, 0/3
//!
//! Whenever a player casts a spell, you may put a +1/+1 counter on this creature.
//! At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature
//! onto other creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForgottenAncient
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&Effect::Choice(
            ChoiceEffect::Counters(CounterChoice::DistributeMovedCounters {
                from: Objects::This,
                to: permanents(creature()),
                kind: CounterKind::PlusOne,
            }),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Forgotten Ancient moves its counter onto another creature in its upkeep",
            )
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[Card::ForgottenAncient, Card::GrizzlyBears, Card::Mountain],
            )
            .hand(P0, &[Card::LightningBolt])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                Resolve,
                ME.counters(Card::ForgottenAncient, CounterKind::PlusOne, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.chooses_number(1),
                ME.counters(Card::ForgottenAncient, CounterKind::PlusOne, 0),
                ME.counters(Card::GrizzlyBears, CounterKind::PlusOne, 1),
            ]),
        ];
}
