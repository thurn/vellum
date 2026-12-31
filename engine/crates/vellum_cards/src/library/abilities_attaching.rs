//! Equipment moving between creatures, where other cards change what it may be attached to.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::ISLAND;

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[
        (
            "Auriok Windwalker",
            &[Scenario::new(
                "Auriok Windwalker attaches Excalibur to a creature that isn't legendary",
            )
            .interaction(&["Excalibur, Sword of Eden"])
            .at(1, P0, TurnStep::Upkeep)
            .library(P0, &[ISLAND; 20])
            .battlefield(
                P1,
                &[
                    "Auriok Windwalker",
                    "Silvercoat Lion",
                    "Excalibur, Sword of Eden",
                    "Plains",
                    "Plains",
                ],
            )
            .library(P1, &[ISLAND; 20])
            .actions(&[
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
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::ActivationAvailable {
                    player: P1,
                    card: "Excalibur, Sword of Eden",
                    available: false,
                }),
                Action::activate(P1, "Auriok Windwalker", 0),
                Action::choose(P1, DecisionKind::Target, "Silvercoat Lion"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Silvercoat Lion",
                    token: false,
                    power: 12,
                    toughness: 2,
                }),
            ])],
        ),
        (
            "Konda's Banner",
            &[Scenario::new(
                "Konda's Banner attaches once On Serra's Wings makes the creature legendary",
            )
            .interaction(&["On Serra's Wings"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Plains",
                    "Plains",
                    "Plains",
                    "Plains",
                    "Plains",
                    "Plains",
                    "Silvercoat Lion",
                    "Konda's Banner",
                ],
            )
            .hand(P0, &["On Serra's Wings"])
            .library(P0, &[ISLAND; 20])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::ActivationAvailable {
                    player: P0,
                    card: "Konda's Banner",
                    available: true,
                }),
                Action::activate(P0, "Konda's Banner", 3),
                Action::cast(P0, "On Serra's Wings"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Silvercoat Lion",
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::activate(P0, "Konda's Banner", 3),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Silvercoat Lion",
                    token: false,
                    power: 5,
                    toughness: 5,
                }),
            ])],
        ),
        (
            "Magnetic Theft",
            &[
                Scenario::new("Magnetic Theft moves an opponent's O-Naginata between creatures")
                    .interaction(&["O-Naginata"])
                    .at(1, P0, TurnStep::Upkeep)
                    .battlefield(P0, &["O-Naginata", "Mountain", "Mountain"])
                    .hand(P0, &["Magnetic Theft", "Magnetic Theft"])
                    .library(P0, &[ISLAND; 20])
                    .battlefield(P1, &["Craw Wurm", "Memnite"])
                    .library(P1, &[ISLAND; 20])
                    .actions(&[
                        Action::pass(P0),
                        Action::pass(P0),
                        Action::cast(P0, "Magnetic Theft"),
                        Action::choose(P0, DecisionKind::Target, "Craw Wurm"),
                        Action::pass(P0),
                        Action::cast(P0, "Magnetic Theft"),
                        Action::choose(P0, DecisionKind::Target, "Memnite"),
                        Action::AdvanceTo {
                            turn: 1,
                            step: TurnStep::PostcombatMain,
                        },
                        Action::assert(Assertion::Pt {
                            player: P1,
                            card: "Craw Wurm",
                            token: false,
                            power: 9,
                            toughness: 4,
                        }),
                        Action::assert(Assertion::Pt {
                            player: P1,
                            card: "Memnite",
                            token: false,
                            power: 1,
                            toughness: 1,
                        }),
                        Action::assert(Assertion::Controls {
                            player: P0,
                            card: "O-Naginata",
                            count: 1,
                        }),
                    ]),
            ],
        ),
        (
            "O-Naginata",
            &[
                Scenario::new("O-Naginata stays on a creature whose power it keeps high enough")
                    .interaction(&["Giant Growth"])
                    .at(1, P0, TurnStep::Upkeep)
                    .battlefield(P0, &["Forest", "Forest", "Forest", "Memnite", "O-Naginata"])
                    .hand(P0, &["Giant Growth"])
                    .library(P0, &[ISLAND; 20])
                    .library(P1, &[ISLAND; 20])
                    .actions(&[
                        Action::pass(P0),
                        Action::pass(P0),
                        Action::cast(P0, "Giant Growth"),
                        Action::activate(P0, "O-Naginata", 2),
                        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                        Action::AdvanceTo {
                            turn: 1,
                            step: TurnStep::EndOfCombat,
                        },
                        Action::assert(Assertion::Pt {
                            player: P0,
                            card: "Memnite",
                            token: false,
                            power: 7,
                            toughness: 4,
                        }),
                        Action::pass(P0),
                        Action::AdvanceTo {
                            turn: 2,
                            step: TurnStep::PrecombatMain,
                        },
                        Action::assert(Assertion::Pt {
                            player: P0,
                            card: "Memnite",
                            token: false,
                            power: 4,
                            toughness: 1,
                        }),
                    ]),
            ],
        ),
        (
            "Golem-Skin Gauntlets",
            &[Scenario::new(
                "Golem-Skin Gauntlets counts each other Equipment moved onto its creature",
            )
            .interaction(&["Heavy Arbalest", "Shuko"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Heavy Arbalest",
                    "Golem-Skin Gauntlets",
                    "Shuko",
                    "Elite Vanguard",
                ],
            )
            .library(P0, &[ISLAND; 20])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Heavy Arbalest", 2),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, "Golem-Skin Gauntlets", 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Elite Vanguard",
                    token: false,
                    power: 4,
                    toughness: 1,
                }),
                Action::activate(P0, "Shuko", 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Elite Vanguard",
                    token: false,
                    power: 6,
                    toughness: 1,
                }),
            ])],
        ),
        (
            "Scythe of the Wretched",
            &[Scenario::new(
                "Scythe of the Wretched returns a creature its wielder killed and moves to it",
            )
            .interaction(&["Serra Angel"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Serra Angel"])
            .library(P0, &[ISLAND; 20])
            .battlefield(
                P1,
                &[
                    "Plains",
                    "Plains",
                    "Plains",
                    "Plains",
                    "Silvercoat Lion",
                    "Scythe of the Wretched",
                ],
            )
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::activate(P1, "Scythe of the Wretched", 2),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, "Silvercoat Lion"),
                Action::choose(P0, DecisionKind::Blocker, "Serra Angel"),
                Action::AdvanceTo {
                    turn: 2,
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
                    card: "Serra Angel",
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Serra Angel",
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Serra Angel",
                    token: false,
                    power: 6,
                    toughness: 6,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
            ])],
        ),
    ];
