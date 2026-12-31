//! Counters moved between permanents and searches that exile by name.

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::{FOREST, ISLAND, SWAMP};

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        "Unlicensed Disintegration",
        &[Scenario::new(
            "Unlicensed Disintegration drains with Dragon's Claw gaining its caster life",
        )
        .interaction(&["Dragon's Claw"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Swamp", "Swamp", "Mountain", "Dragon's Claw"])
        .hand(P0, &["Unlicensed Disintegration"])
        .library(P0, &[ISLAND; 20])
        .battlefield(P1, &["Silvercoat Lion"])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, "Unlicensed Disintegration"),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Unlicensed Disintegration"),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some("Silvercoat Lion"),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 21,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
        ])],
    ),
    (
        "Fairgrounds Trumpeter",
        &[Scenario::new(
            "Converge counters on Woodland Wanderer grow Fairgrounds Trumpeter at end step",
        )
        .interaction(&["Woodland Wanderer"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &["Fairgrounds Trumpeter", "Woodland Wanderer"])
        .library(P0, &[ISLAND; 20])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::cast(P0, "Woodland Wanderer"),
            Action::pass(P0),
            Action::cast(P0, "Fairgrounds Trumpeter"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Woodland Wanderer",
                token: false,
                power: 3,
                toughness: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Fairgrounds Trumpeter",
                token: false,
                power: 3,
                toughness: 3,
            }),
        ])],
    ),
    (
        "Weapon Rack",
        &[
            Scenario::new("A counter moved from Weapon Rack grows Fathom Mage")
                .interaction(&["Fathom Mage"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Wastes", "Wastes", "Wastes", "Wastes", "Fathom Mage"])
                .hand(P0, &["Weapon Rack"])
                .library(P0, &[ISLAND; 20])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Weapon Rack"),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::activate(P0, "Weapon Rack", 1),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Weapon Rack",
                        kind: CounterKind::PlusOne,
                        count: 2,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Fathom Mage",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Arcbound Fiend",
        &[
            Scenario::new("Arcbound Fiend takes a counter from Hagra Constrictor in its upkeep")
                .interaction(&["Hagra Constrictor"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[SWAMP; 9])
                .hand(P0, &["Arcbound Fiend", "Hagra Constrictor"])
                .library(P0, &[ISLAND; 20])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Arcbound Fiend"),
                    Action::pass(P0),
                    Action::cast(P0, "Hagra Constrictor"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P0, DecisionKind::Target, "Hagra Constrictor"),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Arcbound Fiend",
                        kind: CounterKind::PlusOne,
                        count: 4,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Hagra Constrictor",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Fate Transfer",
        &[Scenario::new(
            "Fate Transfer moves Noxious Hatchling's -1/-1 counters to another creature",
        )
        .interaction(&["Noxious Hatchling", "Ruin Processor"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &["Forest", "Forest", "Forest", "Forest", "Ruin Processor"],
        )
        .hand(P0, &["Noxious Hatchling"])
        .library(P0, &[ISLAND; 20])
        .battlefield(P1, &["Swamp", "Swamp"])
        .hand(P1, &["Fate Transfer"])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::cast(P0, "Noxious Hatchling"),
            Action::pass(P1),
            Action::cast(P1, "Fate Transfer"),
            Action::choose(P1, DecisionKind::Target, "Noxious Hatchling"),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::EndOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some("Fate Transfer"),
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Noxious Hatchling",
                token: false,
                power: 6,
                toughness: 6,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Ruin Processor",
                token: false,
                power: 3,
                toughness: 4,
            }),
        ])],
    ),
    (
        "Leech Bonder",
        &[
            Scenario::new("Leech Bonder moves a -1/-1 counter to shrink an opponent's creature")
                .interaction(&["Ley Druid"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[ISLAND; 3])
                .hand(P0, &["Leech Bonder"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Ley Druid"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, "Leech Bonder"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::choose(P0, DecisionKind::Attacker, "Leech Bonder"),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::activate(P0, "Leech Bonder", 1),
                    Action::choose(P0, DecisionKind::Target, "Leech Bonder"),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 19,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Ley Druid"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Leech Bonder",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ],
    ),
    (
        "Roon of the Hidden Realm",
        &[
            Scenario::new("A creature exiled by Roon returns under its owner's control")
                .interaction(&["Perplexing Chimera"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Plains",
                        "Plains",
                        "Roon of the Hidden Realm",
                        "Perplexing Chimera",
                    ],
                )
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Plains", "Plains"])
                .hand(P1, &["Silvercoat Lion"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P1, "Silvercoat Lion"),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::activate(P0, "Roon of the Hidden Realm", 0),
                    Action::choose(P0, DecisionKind::Target, "Perplexing Chimera"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::End,
                    },
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Roon of the Hidden Realm",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Roon of the Hidden Realm",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Silvercoat Lion",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Perplexing Chimera",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Perplexing Chimera",
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Surgical Extraction",
        &[
            Scenario::new("Surgical Extraction exiles every copy of a split card")
                .interaction(&["Breaking // Entering"])
                .at(1, P0, TurnStep::Upkeep)
                .hand(P0, &["Surgical Extraction"])
                .library(P0, &[ISLAND; 20])
                .hand(P1, &["Breaking // Entering"])
                .graveyard(P1, &["Breaking // Entering", "Breaking // Entering"])
                .library(
                    P1,
                    &[
                        "Breaking // Entering",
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
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Surgical Extraction"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Breaking // Entering"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Breaking // Entering"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Breaking // Entering"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Breaking // Entering"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Surgical Extraction"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Breaking // Entering"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Library,
                        card: Some("Breaking // Entering"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Breaking // Entering"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Breaking // Entering"),
                        count: 4,
                    }),
                ]),
        ],
    ),
    (
        "Test of Talents",
        &[
            Scenario::new("Test of Talents exiles every copy of a split card after countering it")
                .interaction(&["Ready // Willing"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Island", "Island"])
                .hand(P0, &["Test of Talents"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Plains", "Forest", "Forest"])
                .hand(P1, &["Ready // Willing", "Ready // Willing"])
                .graveyard(P1, &["Ready // Willing"])
                .library(
                    P1,
                    &[
                        "Ready // Willing",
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
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, "Ready // Willing"),
                    Action::cast(P0, "Test of Talents"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Ready // Willing"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Ready // Willing"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Ready // Willing"),
                    Action::choose(P0, DecisionKind::ChooseUpTo, "Ready // Willing"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Test of Talents"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Ready // Willing"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Library,
                        card: Some("Ready // Willing"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Ready // Willing"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Ready // Willing"),
                        count: 4,
                    }),
                ]),
            Scenario::new(
                "Test of Talents does not find a modal double-faced card by its back face",
            )
            .interaction(&["Flamescroll Celebrant"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Island", "Island"])
            .hand(P0, &["Test of Talents"])
            .library(P0, &[ISLAND; 20])
            .battlefield(P1, &["Plains", "Plains"])
            .hand(P1, &["Flamescroll Celebrant", "Flamescroll Celebrant"])
            .graveyard(P1, &["Flamescroll Celebrant"])
            .library(
                P1,
                &[
                    "Flamescroll Celebrant",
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
                Action::pass(P1),
                Action::pass(P1),
                Action::Cast {
                    player: P1,
                    card: "Flamescroll Celebrant",
                    face: FaceIx::BACK,
                    costs: Castings::NONE,
                },
                Action::cast(P0, "Test of Talents"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Flamescroll Celebrant"),
                    count: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: Some("Flamescroll Celebrant"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some("Flamescroll Celebrant"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Flamescroll Celebrant"),
                    count: 0,
                }),
            ]),
        ],
    ),
];
