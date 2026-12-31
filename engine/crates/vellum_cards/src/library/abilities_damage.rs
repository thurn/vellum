//! Damage dealt by one-shot effects and abilities, meeting cards that react to it.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::ISLAND;

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        "Kessig Forgemaster",
        &[
            Scenario::new("Flameheart Werewolf damages the creatures that block it")
                .interaction(&["Explosive Apparatus", "Stern Constable", "Wily Bandar"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Kessig Forgemaster", "Island"])
                .hand(P0, &["Explosive Apparatus"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Wily Bandar", "Stern Constable", "Island"])
                .hand(P1, &["Explosive Apparatus"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P0, "Explosive Apparatus"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, "Explosive Apparatus"),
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
                    Action::choose(P0, DecisionKind::Attacker, "Kessig Forgemaster"),
                    Action::pass(P1),
                    Action::choose(P1, DecisionKind::Blocker, "Wily Bandar"),
                    Action::choose(P1, DecisionKind::Blocker, "Stern Constable"),
                    Action::choose(P0, DecisionKind::TriggerOrder, "Kessig Forgemaster"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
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
                        card: "Kessig Forgemaster",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Kessig Forgemaster"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Wily Bandar",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Wily Bandar"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Stern Constable",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Stern Constable"),
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Izzet Staticaster",
        &[
            Scenario::new("Izzet Staticaster damages every creature with the target's name")
                .interaction(&["Birds of Paradise"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Izzet Staticaster",
                        "Birds of Paradise",
                        "Birds of Paradise",
                    ],
                )
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Birds of Paradise", "Birds of Paradise"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, "Izzet Staticaster", 0),
                    Action::choose(P0, DecisionKind::Target, "Birds of Paradise"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Birds of Paradise"),
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Birds of Paradise"),
                        count: 2,
                    }),
                ]),
        ],
    ),
    (
        "Jaya Ballard, Task Mage",
        &[
            Scenario::new("Death Pits of Rath destroys each creature that Jaya Ballard damages")
                .interaction(&["Death Pits of Rath"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Jaya Ballard, Task Mage",
                        "Death Pits of Rath",
                        "Mountain",
                        "Mountain",
                        "Mountain",
                        "Mountain",
                        "Mountain",
                        "Mountain",
                        "Mountain",
                    ],
                )
                .hand(P0, &["Silvercoat Lion"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Pillarfield Ox"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, "Jaya Ballard, Task Mage", 2),
                    Action::choose(P0, DecisionKind::TriggerOrder, "Death Pits of Rath"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Jaya Ballard, Task Mage"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Death Pits of Rath",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Silvercoat Lion"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Pillarfield Ox"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 14,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 14,
                    }),
                ]),
            Scenario::new(
                "Repercussion deals Jaya Ballard's creature damage to the controllers too",
            )
            .interaction(&["Repercussion"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Jaya Ballard, Task Mage",
                    "Repercussion",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                ],
            )
            .hand(P0, &["Silvercoat Lion"])
            .library(P0, &[ISLAND; 20])
            .battlefield(P1, &["Pillarfield Ox", "Pillarfield Ox"])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Jaya Ballard, Task Mage", 2),
                Action::choose(P0, DecisionKind::TriggerOrder, "Repercussion"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Jaya Ballard, Task Mage"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Repercussion",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Pillarfield Ox"),
                    count: 2,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 8,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 2,
                }),
            ]),
        ],
    ),
    (
        "Lightning Bolt",
        &[
            Scenario::new("A Tarmogoyf survives a Lightning Bolt that grows it as it resolves")
                .interaction(&["Clear a Path", "Tarmogoyf"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Mountain"])
                .hand(P0, &["Lightning Bolt"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Tarmogoyf"])
                .graveyard(P1, &["Forest", "Clear a Path"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lightning Bolt"),
                    Action::choose(P0, DecisionKind::Target, "Tarmogoyf"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Tarmogoyf",
                        count: 1,
                    }),
                ]),
        ],
    ),
];
