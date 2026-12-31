//! Interactions translated from `XMage`'s keyword ability tests, fourth part.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const EARTHBENDING_LESSON: &[Scenario] =
    &[
        Scenario::new("An earthbent back face returns as its front face when it dies")
            .interaction(&[
                names::ASHAYA_SOUL_OF_THE_WILD,
                names::AZUSAS_MANY_JOURNEYS,
                names::FELL,
            ])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::AZUSAS_MANY_JOURNEYS,
                    names::ASHAYA_SOUL_OF_THE_WILD,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::EARTHBENDING_LESSON, names::FELL])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P0, names::EARTHBENDING_LESSON),
                Action::choose(P0, DecisionKind::Target, "Likeness of the Seeker"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 7,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P0, names::FELL),
                Action::choose(P0, DecisionKind::Target, "Likeness of the Seeker"),
                Action::AdvanceTo {
                    turn: 7,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 7,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 7,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 7,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::AZUSAS_MANY_JOURNEYS,
                    count: 1,
                }),
            ]),
    ];

const AVALANCHE_RIDERS: &[Scenario] =
    &[
        Scenario::new("A blinked Avalanche Riders is not sacrificed by the old object's echo")
            .interaction(&[names::RESTORATION_ANGEL])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[names::AVALANCHE_RIDERS, names::RESTORATION_ANGEL])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::AVALANCHE_RIDERS),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Target, names::FOREST),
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
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, names::PLAINS, 0),
                Action::activate(P0, names::PLAINS, 0),
                Action::activate(P0, names::PLAINS, 0),
                Action::activate(P0, names::PLAINS, 0),
                Action::cast(P0, names::RESTORATION_ANGEL),
                Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::choose(P0, DecisionKind::Target, names::FOREST),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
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
                    card: names::AVALANCHE_RIDERS,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::RESTORATION_ANGEL,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::FOREST,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::FOREST),
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::PLAINS,
                    count: 4,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::PLAINS,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::MOUNTAIN,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::MOUNTAIN,
                    count: 0,
                }),
            ]),
    ];

const ANGEL_OF_SANCTIONS: &[Scenario] = &[
    Scenario::new("A creature Angel of Sanctions exiled returns when the Angel dies")
        .interaction(&[names::DOOM_BLADE, names::WHITE_KNIGHT, names::YOKED_OX])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::ANGEL_OF_SANCTIONS])
        .battlefield(
            P1,
            &[
                names::SWAMP,
                names::SWAMP,
                names::YOKED_OX,
                names::WHITE_KNIGHT,
            ],
        )
        .hand(P1, &[names::DOOM_BLADE])
        .actions(&[
            Action::cast(P0, names::ANGEL_OF_SANCTIONS),
            Action::pass(P1),
            Action::choose(P0, DecisionKind::Target, names::YOKED_OX),
            Action::pass(P1),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::pass(P1),
            Action::cast(P1, names::DOOM_BLADE),
            Action::activate(P0, names::ANGEL_OF_SANCTIONS, 1),
            Action::choose(P0, DecisionKind::Target, names::WHITE_KNIGHT),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Hand,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::ANGEL_OF_SANCTIONS,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::YOKED_OX,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::WHITE_KNIGHT,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::ANGEL_OF_SANCTIONS),
                count: 0,
            }),
        ]),
    Scenario::new("Angel of Sanctions exiles only the creature it targets")
        .interaction(&[names::WHITE_KNIGHT, names::YOKED_OX])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::ANGEL_OF_SANCTIONS])
        .battlefield(P1, &[names::YOKED_OX, names::WHITE_KNIGHT])
        .actions(&[
            Action::cast(P0, names::ANGEL_OF_SANCTIONS),
            Action::choose(P0, DecisionKind::Target, names::YOKED_OX),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::ANGEL_OF_SANCTIONS,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::YOKED_OX,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::WHITE_KNIGHT,
                count: 1,
            }),
        ]),
];

const BARKWEAVE_CRUSHER: &[Scenario] = &[
    Scenario::new("A creature with haste can be enlisted the turn it enters")
        .interaction(&[names::RAGING_GOBLIN])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::MOUNTAIN, names::BARKWEAVE_CRUSHER])
        .hand(P0, &[names::RAGING_GOBLIN])
        .actions(&[
            Action::cast(P0, names::RAGING_GOBLIN),
            Action::choose(P0, DecisionKind::Attacker, names::BARKWEAVE_CRUSHER),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::choose(P0, DecisionKind::ChooseObject, names::RAGING_GOBLIN),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::BARKWEAVE_CRUSHER,
                token: false,
                power: 3,
                toughness: 5,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::BARKWEAVE_CRUSHER,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::RAGING_GOBLIN,
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
        ]),
    Scenario::new("A creature attacking with vigilance can't be enlisted")
        .interaction(&[names::SERRA_ANGEL])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::BARKWEAVE_CRUSHER, names::SERRA_ANGEL])
        .actions(&[
            Action::choose(P0, DecisionKind::Attacker, names::BARKWEAVE_CRUSHER),
            Action::choose(P0, DecisionKind::Attacker, names::SERRA_ANGEL),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::BARKWEAVE_CRUSHER,
                token: false,
                power: 2,
                toughness: 5,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::BARKWEAVE_CRUSHER,
                count: 1,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::SERRA_ANGEL,
                count: 0,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 14,
            }),
        ]),
];

const COLLECTIVE_DEFIANCE: &[Scenario] =
    &[
        Scenario::new("Gaddock Teeg doesn't stop a three-mana spell cast with one mode")
            .interaction(&[names::GADDOCK_TEEG])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
            .hand(P0, &[names::COLLECTIVE_DEFIANCE])
            .battlefield(P1, &[names::GADDOCK_TEEG])
            .actions(&[
                Action::cast(P0, names::COLLECTIVE_DEFIANCE),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 2 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::GADDOCK_TEEG,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::COLLECTIVE_DEFIANCE),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];

const STEADFAST_SENTINEL: &[Scenario] =
    &[
        Scenario::new("Fatal Push kills an eternalized token, whose mana value is 0")
            .interaction(&[names::FATAL_PUSH])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .graveyard(P0, &[names::STEADFAST_SENTINEL])
            .battlefield(P1, &[names::SWAMP])
            .hand(P1, &[names::FATAL_PUSH])
            .actions(&[
                Action::activate(P0, names::STEADFAST_SENTINEL, 0),
                Action::pass(P1),
                Action::cast(P1, names::FATAL_PUSH),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::FATAL_PUSH),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::STEADFAST_SENTINEL,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::STEADFAST_SENTINEL),
                    count: 1,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::EARTHBENDING_LESSON, EARTHBENDING_LESSON),
    (names::AVALANCHE_RIDERS, AVALANCHE_RIDERS),
    (names::ANGEL_OF_SANCTIONS, ANGEL_OF_SANCTIONS),
    (names::BARKWEAVE_CRUSHER, BARKWEAVE_CRUSHER),
    (names::COLLECTIVE_DEFIANCE, COLLECTIVE_DEFIANCE),
    (names::STEADFAST_SENTINEL, STEADFAST_SENTINEL),
];
