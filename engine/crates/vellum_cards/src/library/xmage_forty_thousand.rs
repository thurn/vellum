//! Interactions translated from `XMage`'s Warhammer 40,000 card tests.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const LUCIUS_THE_ETERNAL: &[Scenario] =
    &[
        Scenario::new("Lucius the Eternal is exiled from the graveyard when it dies")
            .interaction(&[names::GO_FOR_THE_THROAT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::LUCIUS_THE_ETERNAL,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::GO_FOR_THE_THROAT, names::GO_FOR_THE_THROAT])
            .battlefield(P1, &[names::GRIZZLY_BEARS])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::GO_FOR_THE_THROAT),
                Action::choose(P0, DecisionKind::Target, names::LUCIUS_THE_ETERNAL),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::LUCIUS_THE_ETERNAL),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::LUCIUS_THE_ETERNAL),
                    count: 0,
                }),
                Action::cast(P0, names::GO_FOR_THE_THROAT),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::LUCIUS_THE_ETERNAL,
                    count: 1,
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 2,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::LUCIUS_THE_ETERNAL,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 1,
                }),
            ]),
    ];

const THE_HORUS_HERESY: &[Scenario] =
    &[Scenario::new("The Horus Heresy resolves its first chapter")
        .interaction(&[names::VOLCANIC_ISLAND, names::MEMNITE, names::GOBLIN_PIKER])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::VOLCANIC_ISLAND,
                names::VOLCANIC_ISLAND,
                names::VOLCANIC_ISLAND,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MEMNITE,
            ],
        )
        .hand(P0, &[names::THE_HORUS_HERESY])
        .battlefield(P1, &[names::ORNITHOPTER, names::GOBLIN_PIKER])
        .library(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .library(
            P1,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::THE_HORUS_HERESY),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Action::choose(P0, DecisionKind::Target, names::GOBLIN_PIKER),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::GOBLIN_PIKER,
                count: 1,
            }),
            Action::pass(P0),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 5,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::GOBLIN_PIKER,
                count: 1,
            }),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::ChooseObject, names::ORNITHOPTER),
            Action::choose(P1, DecisionKind::ChooseObject, names::MEMNITE),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 5,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::GOBLIN_PIKER,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::ORNITHOPTER),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::MEMNITE),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 3,
            }),
        ])];

const THE_RED_TERROR: &[Scenario] =
    &[
        Scenario::new("The Red Terror gets a counter when a red spell damages a player")
            .interaction(&[names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MOUNTAIN, names::THE_RED_TERROR])
            .hand(P0, &[names::LIGHTNING_BOLT])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::THE_RED_TERROR,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::LUCIUS_THE_ETERNAL, LUCIUS_THE_ETERNAL),
    (names::THE_HORUS_HERESY, THE_HORUS_HERESY),
    (names::THE_RED_TERROR, THE_RED_TERROR),
];
