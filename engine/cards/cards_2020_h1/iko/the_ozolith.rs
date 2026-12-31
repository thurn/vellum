// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ozolith {1}
//! Legendary Artifact
//!
//! Whenever a creature you control leaves the battlefield, if it had counters on it, put those
//! counters on The Ozolith.
//! At the beginning of combat on your turn, if The Ozolith has counters on it, you may move all
//! counters from The Ozolith onto target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LEFT: Trigger = Trigger::of(TriggerEvent::Leaves, Subject::A(creature_you_control()));

const COMBAT: Trigger = Trigger::step(TurnStep::BeginningOfCombat, Players::You);

pub static CARD: CardDef = Printed::TheOzolith
    .abilities(&[
        Ability::triggered(&LEFT)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .effect(&put_counters_of(Objects::TriggeredOn, this())),
        Ability::triggered(&COMBAT)
            .only_if(&Condition::Is(this(), with_any_counter()))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::Keyword(&KeywordEffect::MoveAllCounters {
                    from: this(),
                    to: target(),
                }),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an animated ozolith collects the counters of a creature killed by damage")
            .interaction(&[
                "Taiga",
                "March of the Machines",
                "Fertilid",
                "Branching Evolution",
                "Puncture Blast",
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "Taiga",
                    "The Ozolith",
                    "March of the Machines",
                ],
            )
            .hand(P0, &["Fertilid", "Branching Evolution", "Puncture Blast"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Fertilid"),
                Action::pass(P0),
                Action::cast(P0, "Branching Evolution"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Puncture Blast"),
                Action::choose(P0, DecisionKind::Target, "Fertilid"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Fertilid",
                    count: 0,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "The Ozolith",
                    creature: true,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::MinusOne,
                    count: 0,
                }),
            ]),
        Scenario::new("two ozoliths each collect the counters and both pass them on")
            .interaction(&[
                "Bayou",
                "Mirror Gallery",
                "Fertilid",
                "Walking Corpse",
                "Fully Grown",
                "Murder",
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("The Ozolith"),
                    Permanent::new("The Ozolith"),
                    Permanent::new("Mirror Gallery"),
                    Permanent::new("Fertilid").counters(CounterKind::PlusOne, 2),
                    Permanent::new("Walking Corpse"),
                ],
            )
            .hand(P0, &["Fully Grown", "Murder"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Fully Grown"),
                Action::choose(P0, DecisionKind::Target, "Fertilid"),
                Action::pass(P0),
                Action::cast(P0, "Murder"),
                Action::choose(P0, DecisionKind::Target, "Fertilid"),
                Action::choose(P0, DecisionKind::TriggerOrder, "The Ozolith"),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Fertilid",
                    count: 0,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Walking Corpse",
                    kind: CounterKind::PlusOne,
                    count: 4,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Walking Corpse",
                    kind: CounterKind::Trample,
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::Trample,
                    count: 0,
                }),
            ]),
        Scenario::new("the ozolith collects plus one and trample counters from a dead creature")
            .interaction(&["Bayou", "Fertilid", "Fully Grown", "Murder"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("Bayou"),
                    Permanent::new("The Ozolith"),
                    Permanent::new("Fertilid").counters(CounterKind::PlusOne, 2),
                ],
            )
            .hand(P0, &["Fully Grown", "Murder"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Fully Grown"),
                Action::pass(P0),
                Action::cast(P0, "Murder"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Fertilid",
                    count: 0,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::Trample,
                    count: 1,
                }),
            ]),
        Scenario::new("the ozolith keeps its counters when tatterkite can't have them")
            .interaction(&["Tatterkite"])
            .permanents(
                P0,
                &[
                    Permanent::new("The Ozolith").counters(CounterKind::PlusOne, 2),
                    Permanent::new("Tatterkite"),
                ],
            )
            .at(1, P0, TurnStep::PrecombatMain)
            .actions(&[
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "The Ozolith",
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Tatterkite",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];
}
