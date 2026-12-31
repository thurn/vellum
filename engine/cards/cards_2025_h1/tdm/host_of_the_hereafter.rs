// Generated from the card store by `just card header`: notes go below the end marker.
//! Host of the Hereafter {2}{B}{G}
//! Creature — Zombie Warlock, 2/2
//!
//! This creature enters with two +1/+1 counters on it.
//! Whenever this creature or another creature you control dies, if it had counters on it, put its
//! counters on up to one target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HostOfTheHereafter
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::ThisOr(creature_you_control()),
                )
            },
        )
        .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&put_counters_of(Objects::TriggeredOn, target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Host of the Hereafter moves its counters when Hero's Downfall destroys it")
            .interaction(&[Card::Bayou, Card::BearCub, Card::HerosDownfall])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::BearCub,
                ],
            )
            .hand(P0, &[Card::HostOfTheHereafter, Card::HerosDownfall])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::HostOfTheHereafter),
                Action::pass(P0),
                Action::cast(P0, Card::HerosDownfall),
                Action::choose(P0, DecisionKind::Target, Card::HostOfTheHereafter),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BearCub,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::BearCub,
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
            ]),
        Scenario::new("Host of the Hereafter moves no counters when Feed the Serpent exiles it")
            .interaction(&[Card::Bayou, Card::BearCub, Card::FeedTheSerpent])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::Bayou,
                    Card::BearCub,
                ],
            )
            .hand(P0, &[Card::HostOfTheHereafter, Card::FeedTheSerpent])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::HostOfTheHereafter),
                Action::pass(P0),
                Action::cast(P0, Card::FeedTheSerpent),
                Action::choose(P0, DecisionKind::Target, Card::HostOfTheHereafter),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::BearCub,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::BearCub,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}
