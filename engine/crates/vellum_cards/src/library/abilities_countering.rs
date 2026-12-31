//! Spells countered, where other cards change what the countered spell is or whether it can be.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::{FOREST, ISLAND};

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        "Loxodon Smiter",
        &[
            Scenario::new("Counterspell resolves without countering Loxodon Smiter")
                .interaction(&["Counterspell"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Forest", "Forest", "Plains", "Plains"])
                .hand(P0, &["Loxodon Smiter"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Island", "Island"])
                .hand(P1, &["Counterspell"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Loxodon Smiter"),
                    Action::cast(P1, "Counterspell"),
                    Action::AdvanceTo {
                        turn: 1,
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
                        card: "Loxodon Smiter",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Counterspell"),
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Counterbalance",
        &[
            Scenario::new("Counterbalance counters with a split card of the same total mana value")
                .interaction(&["Wear // Tear"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[FOREST; 3])
                .hand(P0, &["Nessian Courser"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Counterbalance", "Island", "Island"])
                .library(
                    P1,
                    &[
                        "Wear // Tear",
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
                    Action::cast(P0, "Nessian Courser"),
                    Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 1,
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
                        card: "Nessian Courser",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Nessian Courser"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 0,
                    }),
                ]),
        ],
    ),
    (
        "Counterspell",
        &[
            Scenario::new("Counterspell counters one half of a split card")
                .interaction(&["Boom // Bust"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Mountain", "Mountain"])
                .hand(P0, &["Boom // Bust"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Island", "Island"])
                .hand(P1, &["Counterspell"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Boom // Bust"),
                    Action::cast(P1, "Counterspell"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Boom // Bust"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Counterspell"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Mountain",
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Island",
                        count: 2,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
        ],
    ),
    (
        "Twincast",
        &[
            Scenario::new(
                "A copied Memory Lapse puts the original Memory Lapse on top of its library",
            )
            .interaction(&["Lightning Bolt", "Memory Lapse"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Mountain", "Island", "Island"])
            .hand(P0, &["Lightning Bolt", "Twincast"])
            .library(P0, &[ISLAND; 20])
            .battlefield(P1, &["Island", "Island"])
            .hand(P1, &["Memory Lapse"])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::cast(P1, "Memory Lapse"),
                Action::cast(P0, "Twincast"),
                Action::choose(P0, DecisionKind::Target, "Memory Lapse"),
                Action::choose(P0, DecisionKind::Target, "Memory Lapse"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Twincast"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: Some("Memory Lapse"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
            Scenario::new("A copied Dissipate exiles the original Dissipate")
                .interaction(&["Dissipate", "Lightning Bolt"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Mountain", "Island", "Island"])
                .hand(P0, &["Lightning Bolt", "Twincast"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &[ISLAND; 3])
                .hand(P1, &["Dissipate"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lightning Bolt"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::pass(P0),
                    Action::cast(P1, "Dissipate"),
                    Action::cast(P0, "Twincast"),
                    Action::choose(P0, DecisionKind::Target, "Dissipate"),
                    Action::choose(P0, DecisionKind::Target, "Dissipate"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Lightning Bolt"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Twincast"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Dissipate"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                ]),
        ],
    ),
    (
        "Second Guess",
        &[
            Scenario::new("Second Guess counters the second spell of a turn")
                .interaction(&["Lightning Bolt", "Shock"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Mountain", "Mountain", "Island", "Island"])
                .hand(P0, &["Lightning Bolt", "Shock", "Second Guess"])
                .library(P0, &[ISLAND; 20])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lightning Bolt"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::cast(P0, "Shock"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::cast(P0, "Second Guess"),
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
                        life: 17,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 3,
                    }),
                ]),
        ],
    ),
];
