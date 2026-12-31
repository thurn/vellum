//! Permanents entering the battlefield, where other cards change how they enter or who
//! controls them.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::{ISLAND, PLAINS, SWAMP};

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        "Banisher Priest",
        &[
            Scenario::new("A Banisher Priest that dies before its trigger resolves exiles nothing")
                .interaction(&["Incinerate", "Rockslide Elemental"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[PLAINS; 3])
                .hand(P0, &["Banisher Priest"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Mountain", "Mountain", "Rockslide Elemental"])
                .hand(P1, &["Incinerate"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, "Banisher Priest"),
                    Action::pass(P1),
                    Action::cast(P1, "Incinerate"),
                    Action::choose(P1, DecisionKind::Target, "Banisher Priest"),
                    Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Rockslide Elemental",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Banisher Priest",
                        count: 0,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Rockslide Elemental",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ],
    ),
    (
        "Bronzehide Lion",
        &[
            Scenario::new("A Bronzehide Lion that dies returns as an Aura on another creature")
                .interaction(&["Terror"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Bronzehide Lion",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Swamp",
                        "Grizzly Bears",
                    ],
                )
                .hand(P0, &["Terror"])
                .library(P0, &[ISLAND; 20])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Terror"),
                    Action::choose(P0, DecisionKind::Target, "Bronzehide Lion"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Bronzehide Lion"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Bronzehide Lion",
                        count: 1,
                    }),
                    Action::assert(Assertion::Creature {
                        player: P0,
                        card: "Bronzehide Lion",
                        creature: false,
                    }),
                ]),
        ],
    ),
    (
        "Gather Specimens",
        &[
            Scenario::new(
                "Gather Specimens takes a creature that Dread Return puts onto the battlefield",
            )
            .interaction(&["Dread Return"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[ISLAND; 6])
            .hand(P0, &["Gather Specimens"])
            .library(
                P0,
                &[
                    "Memnite", "Memnite", "Memnite", "Memnite", "Memnite", "Memnite", "Memnite",
                    "Memnite", "Memnite", "Memnite", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &[SWAMP; 5])
            .hand(P1, &["Dread Return"])
            .graveyard(P1, &["Memnite"])
            .library(
                P1,
                &[
                    "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp",
                    "Swamp", "Swamp", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Gather Specimens"),
                Action::cast(P1, "Dread Return"),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Memnite",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Memnite",
                    count: 0,
                }),
            ]),
            Scenario::new(
                "A creature taken by Gather Specimens stays taken when it returns from exile",
            )
            .interaction(&["Disenchant", "Oblivion Ring"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Plains", "Plains", "Plains", "Plains", "Plains", "Plains", "Plains", "Plains",
                    "Plains", "Plains", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .hand(P0, &["Disenchant", "Oblivion Ring", "Gather Specimens"])
            .library(
                P0,
                &[
                    "Plains", "Plains", "Plains", "Plains", "Plains", "Plains", "Plains", "Plains",
                    "Plains", "Plains", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &["Memnite"])
            .library(
                P1,
                &[
                    "Plains", "Plains", "Plains", "Plains", "Plains", "Plains", "Plains", "Plains",
                    "Plains", "Plains", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::cast(P0, "Gather Specimens"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Oblivion Ring"),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Disenchant"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Memnite",
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Memnite",
                    count: 1,
                }),
            ]),
        ],
    ),
    (
        "Greenbelt Rampager",
        &[
            Scenario::new(
                "A Greenbelt Rampager cast by another player returns to its owner's hand",
            )
            .interaction(&["Gonti, Lord of Luxury"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[SWAMP; 10])
            .hand(P0, &["Gonti, Lord of Luxury"])
            .library(P0, &[ISLAND; 20])
            .library(
                P1,
                &[
                    "Greenbelt Rampager",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                ],
            )
            .actions(&[
                Action::cast(P0, "Gonti, Lord of Luxury"),
                Action::choose(P0, DecisionKind::ChooseObject, "Greenbelt Rampager"),
                Action::cast(P0, "Greenbelt Rampager"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::PlayerCounters {
                    player: P0,
                    kind: CounterKind::Energy,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Greenbelt Rampager",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some("Greenbelt Rampager"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some("Greenbelt Rampager"),
                    count: 1,
                }),
            ]),
        ],
    ),
    (
        "Master Biomancer",
        &[Scenario::new(
            "Corpsejack Menace doubles the counters Master Biomancer gives a creature",
        )
        .interaction(&["Corpsejack Menace", "Mindeye Drake"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                "Island",
                "Island",
                "Forest",
                "Forest",
                "Swamp",
                "Master Biomancer",
            ],
        )
        .hand(P0, &["Corpsejack Menace", "Mindeye Drake"])
        .library(P0, &[ISLAND; 20])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::cast(P0, "Corpsejack Menace"),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P1),
            Action::cast(P0, "Mindeye Drake"),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 3,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Master Biomancer",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Corpsejack Menace",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Mindeye Drake",
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Master Biomancer",
                token: false,
                power: 2,
                toughness: 4,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Corpsejack Menace",
                token: false,
                power: 6,
                toughness: 6,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Mindeye Drake",
                token: false,
                power: 6,
                toughness: 9,
            }),
        ])],
    ),
];
