//! Cards exiled and returned, where other cards change what the returned object is.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::{ISLAND, MOUNTAIN};

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        "Cloudshift",
        &[
            Scenario::new("A blinked creature can block after Fervent Cathar said it couldn't")
                .interaction(&["Fervent Cathar", "Timberland Guide"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Plains", "Timberland Guide"])
                .hand(P0, &["Cloudshift"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &[MOUNTAIN; 3])
                .hand(P1, &["Fervent Cathar"])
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
                    Action::cast(P1, "Fervent Cathar"),
                    Action::pass(P0),
                    Action::choose(P1, DecisionKind::Target, "Timberland Guide"),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::choose(P1, DecisionKind::Attacker, "Fervent Cathar"),
                    Action::cast(P0, "Cloudshift"),
                    Action::choose(P0, DecisionKind::Target, "Timberland Guide"),
                    Action::choose(P0, DecisionKind::Blocker, "Timberland Guide"),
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
                        player: P1,
                        card: "Fervent Cathar",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Timberland Guide",
                        count: 0,
                    }),
                ]),
            Scenario::new(
                "Cloudshift returns a stolen creature under the control of the player who cast it",
            )
            .interaction(&["Act of Treason"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Plains", "Plains", "Plains", "Mountain", "Mountain", "Mountain",
                ],
            )
            .hand(P0, &["Act of Treason", "Cloudshift"])
            .library(P0, &[ISLAND; 20])
            .battlefield(P1, &["Silvercoat Lion"])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::cast(P0, "Act of Treason"),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Cloudshift"),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Cloudshift"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Act of Treason"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Silvercoat Lion",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Silvercoat Lion",
                    count: 0,
                }),
            ]),
            Scenario::new(
                "Cloudshift frees a creature from Lignify and its enters ability triggers",
            )
            .interaction(&["Lignify", "Lone Missionary", "Savannah"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Savannah", "Savannah", "Savannah", "Lone Missionary"])
            .hand(P0, &["Lignify", "Cloudshift"])
            .library(P0, &[ISLAND; 20])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Lone Missionary",
                    token: false,
                    power: 2,
                    toughness: 1,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Lignify"),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Lone Missionary",
                    token: false,
                    power: 0,
                    toughness: 4,
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Cloudshift"),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Cloudshift"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lignify"),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Lone Missionary",
                    token: false,
                    power: 2,
                    toughness: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 24,
                }),
            ]),
            Scenario::new("A blinked Elvish Mystic is an Elf again after Lignify falls off")
                .interaction(&[
                    "Elvish Mystic",
                    "Elvish Vanguard",
                    "Lignify",
                    "Savannah",
                    "Orchard Warden",
                ])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Savannah",
                        "Savannah",
                        "Savannah",
                        "Elvish Mystic",
                        "Elvish Vanguard",
                        "Orchard Warden",
                    ],
                )
                .hand(P0, &["Lignify", "Cloudshift"])
                .library(P0, &[ISLAND; 20])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Elvish Mystic",
                        token: false,
                        power: 1,
                        toughness: 1,
                    }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lignify"),
                    Action::choose(P0, DecisionKind::Target, "Elvish Mystic"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Elvish Mystic",
                        token: false,
                        power: 0,
                        toughness: 4,
                    }),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Cloudshift"),
                    Action::choose(P0, DecisionKind::Target, "Elvish Mystic"),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::Upkeep,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Cloudshift"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Lignify"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Elvish Mystic",
                        token: false,
                        power: 1,
                        toughness: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Elvish Vanguard",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ],
    ),
    (
        "Conjurer's Closet",
        &[
            Scenario::new("Conjurer's Closet keeps a creature stolen by Act of Treason")
                .interaction(&["Act of Treason"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &["Mountain", "Mountain", "Mountain", "Conjurer's Closet"],
                )
                .hand(P0, &["Act of Treason"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Silvercoat Lion"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Act of Treason"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Conjurer's Closet",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Act of Treason"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Silvercoat Lion",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Silvercoat Lion",
                        count: 0,
                    }),
                ]),
        ],
    ),
    (
        "Turn to Mist",
        &[Scenario::new(
            "A creature returned by Turn to Mist has its enters ability despite Lignify",
        )
        .interaction(&["Lignify", "Lone Missionary"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                "Forest",
                "Forest",
                "Forest",
                "Island",
                "Island",
                "Island",
                "Lone Missionary",
            ],
        )
        .hand(P0, &["Lignify", "Turn to Mist"])
        .library(P0, &[ISLAND; 20])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Lone Missionary",
                token: false,
                power: 2,
                toughness: 1,
            }),
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, "Lignify"),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Lone Missionary",
                token: false,
                power: 0,
                toughness: 4,
            }),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, "Turn to Mist"),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Turn to Mist"),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Lignify"),
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Lone Missionary",
                token: false,
                power: 2,
                toughness: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 24,
            }),
        ])],
    ),
    (
        "Gisa, Glorious Resurrector",
        &[
            Scenario::new("Gisa returns the creature she exiled at her controller's next upkeep")
                .interaction(&["Lightning Bolt"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Gisa, Glorious Resurrector", "Mountain"])
                .hand(P0, &["Lightning Bolt"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Memnite"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lightning Bolt"),
                    Action::choose(P0, DecisionKind::Target, "Memnite"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Memnite",
                        count: 1,
                    }),
                ]),
            Scenario::new("A blinked Gisa no longer returns what she exiled before")
                .interaction(&["Flicker", "Lightning Bolt"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Gisa, Glorious Resurrector",
                        "Mountain",
                        "Mountain",
                        "Plains",
                        "Plains",
                    ],
                )
                .hand(P0, &["Lightning Bolt", "Flicker"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Memnite"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lightning Bolt"),
                    Action::choose(P0, DecisionKind::Target, "Memnite"),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, "Flicker"),
                    Action::choose(P0, DecisionKind::Target, "Gisa, Glorious Resurrector"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Memnite",
                        count: 0,
                    }),
                ]),
        ],
    ),
    (
        "Myr Superion",
        &[Scenario::new("Mana from Palladium Myr casts Myr Superion")
            .interaction(&["Palladium Myr"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Palladium Myr"])
            .hand(P0, &["Myr Superion"])
            .library(P0, &[ISLAND; 20])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::cast(P0, "Myr Superion"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Myr Superion",
                    count: 1,
                }),
            ])],
    ),
];
