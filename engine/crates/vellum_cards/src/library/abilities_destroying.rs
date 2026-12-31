//! Destroying and sacrificing, meeting cards that change what can be affected.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::Assertion;

use crate::names::{FOREST, ISLAND, SWAMP};

/// Each scenario by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (
        "Bane of Progress",
        &[
            Scenario::new("Bane of Progress destroys a copy of an artifact and counts it")
                .interaction(&["Crucible of Worlds", "Stolen Identity"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Crucible of Worlds",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                        "Island",
                    ],
                )
                .hand(P0, &["Stolen Identity"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &[FOREST; 6])
                .hand(P1, &["Bane of Progress"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Stolen Identity"),
                    Action::cast(P1, "Bane of Progress"),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Stolen Identity"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Crucible of Worlds",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Bane of Progress",
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P1,
                        card: "Bane of Progress",
                        token: false,
                        power: 4,
                        toughness: 4,
                    }),
                ]),
        ],
    ),
    (
        "Boil",
        &[
            Scenario::new("Boil destroys every land with the Island type")
                .interaction(&["Breeding Pool"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Island", "Breeding Pool", "Mountain", "Mountain"])
                .hand(P0, &["Boil"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Island", "Breeding Pool", "Mountain", "Mountain"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Boil"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Island",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Breeding Pool",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Mountain",
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Island",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Breeding Pool",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Mountain",
                        count: 2,
                    }),
                ]),
        ],
    ),
    (
        "Destroy the Evidence",
        &[
            Scenario::new("Destroy the Evidence mills for an indestructible land that survives")
                .interaction(&["Darksteel Citadel"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[SWAMP; 5])
                .hand(P0, &["Destroy the Evidence"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Darksteel Citadel", "Darksteel Citadel"])
                .library(
                    P1,
                    &[
                        "Silvercoat Lion",
                        "Silvercoat Lion",
                        "Forest",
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
                    Action::cast(P0, "Destroy the Evidence"),
                    Action::choose(P0, DecisionKind::Target, "Darksteel Citadel"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Destroy the Evidence"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Darksteel Citadel"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Forest"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Silvercoat Lion"),
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Darksteel Citadel",
                        count: 2,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
            Scenario::new("Destroy the Evidence does nothing when its land is blinked")
                .interaction(&["Ghostly Flicker"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[SWAMP; 5])
                .hand(P0, &["Destroy the Evidence"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Mountain", "Mountain", "Island"])
                .hand(P1, &["Ghostly Flicker"])
                .library(
                    P1,
                    &[
                        "Silvercoat Lion",
                        "Silvercoat Lion",
                        "Forest",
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
                    Action::cast(P0, "Destroy the Evidence"),
                    Action::choose(P0, DecisionKind::Target, "Mountain"),
                    Action::cast(P1, "Ghostly Flicker"),
                    Action::choose(P1, DecisionKind::Target, "Mountain"),
                    Action::choose(P1, DecisionKind::Target, "Island"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Destroy the Evidence"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Ghostly Flicker"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Mountain",
                        count: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Island",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
        ],
    ),
    (
        "Hideous End",
        &[
            Scenario::new("Hideous End destroys an artifact creature that isn't black")
                .interaction(&["Copper Myr"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[SWAMP; 3])
                .hand(P0, &["Hideous End"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Copper Myr"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Hideous End"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Copper Myr",
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 18,
                    }),
                ]),
        ],
    ),
    (
        "Leave No Trace",
        &[
            Scenario::new("Leave No Trace spares an enchantment of another color")
                .interaction(&["Back from the Brink", "Asceticism", "Awakening Zone"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Plains", "Plains"])
                .hand(P0, &["Leave No Trace"])
                .library(P0, &[ISLAND; 20])
                .battlefield(P1, &["Asceticism", "Awakening Zone", "Back from the Brink"])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Leave No Trace"),
                    Action::choose(P0, DecisionKind::Target, "Asceticism"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Asceticism",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Awakening Zone",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Back from the Brink",
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Nature's Claim",
        &[
            Scenario::new(
                "Nature's Claim destroys an artifact creature and its controller gains life",
            )
            .interaction(&["Gold-Forged Sentinel"])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Forest", "Gold-Forged Sentinel"])
            .hand(P0, &["Nature's Claim"])
            .library(P0, &[ISLAND; 20])
            .library(P1, &[ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Nature's Claim"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Nature's Claim"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Gold-Forged Sentinel"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 24,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
            Scenario::new("Nature's Claim gains life when its target is indestructible")
                .interaction(&["Darksteel Gargoyle"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Forest", "Darksteel Gargoyle"])
                .hand(P0, &["Nature's Claim"])
                .library(P0, &[ISLAND; 20])
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Nature's Claim"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Nature's Claim"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Darksteel Gargoyle",
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 24,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                ]),
        ],
    ),
    (
        "Unlicensed Disintegration",
        &[Scenario::new(
            "Unlicensed Disintegration spares an indestructible creature and still drains",
        )
        .interaction(&["Avacyn, Angel of Hope", "Sol Ring"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Mountain", "Swamp", "Swamp", "Sol Ring"])
        .hand(P0, &["Unlicensed Disintegration"])
        .library(P0, &[ISLAND; 20])
        .battlefield(P1, &["Balduvian Bears", "Avacyn, Angel of Hope"])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::cast(P0, "Unlicensed Disintegration"),
            Action::choose(P0, DecisionKind::Target, "Balduvian Bears"),
            Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Unlicensed Disintegration"),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Balduvian Bears",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Avacyn, Angel of Hope",
                count: 1,
            }),
        ])],
    ),
    (
        "Wrath of God",
        &[
            Scenario::new("Wrath of God spares only the indestructible creatures")
                .interaction(&["Darksteel Gargoyle", "Mossbridge Troll"])
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        "Plains",
                        "Plains",
                        "Plains",
                        "Plains",
                        "Silvercoat Lion",
                        "Mossbridge Troll",
                        "Darksteel Gargoyle",
                    ],
                )
                .hand(P0, &["Wrath of God"])
                .library(P0, &[ISLAND; 20])
                .battlefield(
                    P1,
                    &["Silvercoat Lion", "Mossbridge Troll", "Darksteel Gargoyle"],
                )
                .library(P1, &[ISLAND; 20])
                .actions(&[
                    Action::cast(P0, "Wrath of God"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Silvercoat Lion",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Mossbridge Troll",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Darksteel Gargoyle",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Silvercoat Lion",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Mossbridge Troll",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Darksteel Gargoyle",
                        count: 1,
                    }),
                ]),
        ],
    ),
    (
        "Martyr's Bond",
        &[Scenario::new(
            "Martyr's Bond makes a player sacrifice a creature with protection from white",
        )
        .interaction(&["Bottle Gnomes", "Stormbreath Dragon"])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Martyr's Bond", "Bottle Gnomes"])
        .library(P0, &[ISLAND; 20])
        .battlefield(P1, &["Stormbreath Dragon"])
        .library(P1, &[ISLAND; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, "Bottle Gnomes", 0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 23,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Bottle Gnomes"),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Martyr's Bond",
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: "Stormbreath Dragon",
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some("Stormbreath Dragon"),
                count: 1,
            }),
        ])],
    ),
];
