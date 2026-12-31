// Generated from the card store by `just card header`: notes go below the end marker.
//! Pelt Collector {G}
//! Creature — Elf Warrior, 1/1
//!
//! Whenever another creature you control enters or dies, if that creature's power is greater than
//! this creature's, put a +1/+1 counter on this creature.
//! As long as this creature has three or more +1/+1 counters on it, it has trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ANOTHER_DIES: Trigger =
    Trigger::of(TriggerEvent::Dies, Subject::Another(creature_you_control()));
static ANOTHER_ENTERS_OR_DIES: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(creature_you_control()),
)
.also(&ANOTHER_DIES);
static BIGGER: Condition = Condition::Compare(
    Amount::Power(Objects::TriggeredOn),
    Comparison::MoreThan,
    Amount::Power(Objects::This),
);

pub static CARD: CardDef = Printed::PeltCollector
    .abilities(&[
        Ability::triggered(&ANOTHER_ENTERS_OR_DIES)
            .only_if(&BIGGER)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("pelt collector compares a dying creature shrunk by scar")
            .interaction(&["Bayou", "Scar"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Pelt Collector", "Bayou", "Bayou", "Bayou"])
            .hand(P0, &["Grizzly Bears", "Scar"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Grizzly Bears"),
                Action::pass(P0),
                Action::cast(P0, "Scar"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Pelt Collector",
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Pelt Collector",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
        Scenario::new("pelt collector ignores a creature no bigger than itself after giant growth")
            .interaction(&["Giant Growth"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Pelt Collector", "Forest", "Forest", "Forest"])
            .hand(P0, &["Grizzly Bears", "Giant Growth"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Grizzly Bears"),
                Action::pass(P0),
                Action::cast(P0, "Giant Growth"),
                Action::choose(P0, DecisionKind::Target, "Pelt Collector"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Pelt Collector",
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Pelt Collector",
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
        Scenario::new("pelt collector grows for a bigger creature entering and again dying")
            .interaction(&["Bayou", "Karstoderm", "Murder"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Pelt Collector",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                ],
            )
            .hand(P0, &["Karstoderm", "Murder"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Karstoderm"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Murder"),
                Action::choose(P0, DecisionKind::Target, "Karstoderm"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Pelt Collector",
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Pelt Collector",
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
            ]),
        Scenario::new("pelt collector grows when a bigger creature dies")
            .interaction(&["Bayou", "Murder"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Pelt Collector",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                    "Bayou",
                ],
            )
            .hand(P0, &["Grizzly Bears", "Murder"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Grizzly Bears"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Murder"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Pelt Collector",
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Pelt Collector",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
        Scenario::new("pelt collector grows when a bigger creature enters")
            .interaction(&["Karstoderm"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Pelt Collector", "Forest", "Forest", "Forest", "Forest"],
            )
            .hand(P0, &["Karstoderm"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Karstoderm"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Pelt Collector",
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Pelt Collector",
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];
}
