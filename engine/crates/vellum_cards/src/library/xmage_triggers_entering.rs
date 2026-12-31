//! Interactions translated from `XMage`'s trigger tests: permanents entering and mana spent.

use crate::names;
use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const SOUL_WARDEN: &[Scenario] =
    &[
        Scenario::new("Clever Impersonator copying Soul Warden sees the next creature enter")
            .interaction(&[names::CLEVER_IMPERSONATOR, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::PLAINS, names::SILVERCOAT_LION])
            .hand(P0, &[names::SOUL_WARDEN])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
            )
            .hand(P1, &[names::CLEVER_IMPERSONATOR])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::SOUL_WARDEN),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P1, names::CLEVER_IMPERSONATOR),
                Action::choose(P1, DecisionKind::ChooseUpTo, names::SILVERCOAT_LION),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SOUL_WARDEN,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SILVERCOAT_LION,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::SILVERCOAT_LION,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 21,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];

const BLACK_KNIGHT: &[Scenario] = &[
    Scenario::new(
        "Dread Cacodemon cast from hand destroys the opposing creatures and taps its own",
    )
    .interaction(&[names::DREAD_CACODEMON, names::TYPHOID_RATS])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::BLACK_KNIGHT,
            names::BLACK_KNIGHT,
        ],
    )
    .hand(P0, &[names::DREAD_CACODEMON])
    .library(P0, &[names::ISLAND; 20])
    .battlefield(
        P1,
        &[
            names::SWAMP,
            names::SWAMP,
            names::TYPHOID_RATS,
            names::TYPHOID_RATS,
        ],
    )
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, names::DREAD_CACODEMON),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P1,
            card: names::TYPHOID_RATS,
            count: 0,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: names::DREAD_CACODEMON,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: names::BLACK_KNIGHT,
            count: 2,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: names::BLACK_KNIGHT,
            count: 2,
        }),
        Action::assert(Assertion::Tapped {
            player: P1,
            card: names::BLACK_KNIGHT,
            count: 0,
        }),
        Action::assert(Assertion::Tapped {
            player: P0,
            card: names::DREAD_CACODEMON,
            count: 0,
        }),
    ]),
    Scenario::new("Reanimate putting Dread Cacodemon back does not destroy or tap anything")
        .interaction(&[
            names::DREAD_CACODEMON,
            names::REANIMATE,
            names::TYPHOID_RATS,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::BLACK_KNIGHT,
                names::BLACK_KNIGHT,
            ],
        )
        .hand(P0, &[names::REANIMATE])
        .graveyard(P0, &[names::DREAD_CACODEMON])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(
            P1,
            &[
                names::SWAMP,
                names::SWAMP,
                names::TYPHOID_RATS,
                names::TYPHOID_RATS,
            ],
        )
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::REANIMATE),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::TYPHOID_RATS,
                count: 2,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::REANIMATE),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::DREAD_CACODEMON,
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::BLACK_KNIGHT,
                count: 2,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::BLACK_KNIGHT,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P1,
                card: names::BLACK_KNIGHT,
                count: 0,
            }),
            Action::assert(Assertion::Tapped {
                player: P0,
                card: names::DREAD_CACODEMON,
                count: 0,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 10,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
        ]),
];

const NOXIOUS_GHOUL: &[Scenario] =
    &[
        Scenario::new("Noxious Ghoul shrinks every non-Zombie when Zephyr Falcon is in the way")
            .interaction(&[
                names::SCATHE_ZOMBIES,
                names::SILVERCOAT_LION,
                names::ZEPHYR_FALCON,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::NOXIOUS_GHOUL])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::ZEPHYR_FALCON,
                    names::SILVERCOAT_LION,
                    names::SCATHE_ZOMBIES,
                ],
            )
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::NOXIOUS_GHOUL),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::NOXIOUS_GHOUL,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::SILVERCOAT_LION,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::SCATHE_ZOMBIES,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::ZEPHYR_FALCON),
                    count: 1,
                }),
            ]),
    ];

const HARMONIC_SLIVER: &[Scenario] =
    &[
        Scenario::new("Reanimate returns Harmonic Sliver and it destroys Juggernaut")
            .interaction(&[names::JUGGERNAUT, names::REANIMATE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SWAMP])
            .hand(P0, &[names::REANIMATE])
            .graveyard(P0, &[names::HARMONIC_SLIVER])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::JUGGERNAUT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::REANIMATE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::HARMONIC_SLIVER,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::REANIMATE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::JUGGERNAUT),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
            ]),
    ];

const BATTLE_SLIVER: &[Scenario] =
    &[
        Scenario::new("Battle Sliver pumps the Harmonic Sliver that destroys Juggernaut")
            .interaction(&[names::HARMONIC_SLIVER, names::JUGGERNAUT, names::REANIMATE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::HARMONIC_SLIVER, names::SWAMP])
            .hand(P0, &[names::REANIMATE])
            .graveyard(P0, &[names::BATTLE_SLIVER])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::JUGGERNAUT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::REANIMATE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::HARMONIC_SLIVER,
                    token: false,
                    power: 3,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::BATTLE_SLIVER,
                    token: false,
                    power: 5,
                    toughness: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::REANIMATE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::JUGGERNAUT),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 15,
                }),
            ]),
    ];

const WANDERTALE_MENTOR: &[Scenario] =
    &[
        Scenario::new("Wandertale Mentor gets nothing when Cloaked Siren costs less than 4")
            .interaction(&[names::CLOAKED_SIREN])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::WANDERTALE_MENTOR])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
            )
            .hand(P1, &[names::CLOAKED_SIREN])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P1, names::CLOAKED_SIREN),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::WANDERTALE_MENTOR,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];

const TAIGA: &[Scenario] =
    &[
        Scenario::new("Wandertale Mentor counts mana spent before it was cast toward expending 4")
            .interaction(&[names::WANDERTALE_MENTOR])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[names::TAIGA, names::TAIGA, names::TAIGA, names::TAIGA],
            )
            .hand(P0, &[names::WANDERTALE_MENTOR, names::GRIZZLY_BEARS])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::WANDERTALE_MENTOR),
                Action::cast(P0, names::GRIZZLY_BEARS),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::WANDERTALE_MENTOR,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];

const DEVKARIN_DISSIDENT: &[Scenario] = &[Scenario::new(
    "Devkarin Dissident's ability mana does not reach Wandertale Mentor's expend 4",
)
.interaction(&[names::WANDERTALE_MENTOR])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[
        names::WANDERTALE_MENTOR,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::DEVKARIN_DISSIDENT,
    ],
)
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::activate(P0, names::DEVKARIN_DISSIDENT, 0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Counters {
        player: P0,
        card: names::WANDERTALE_MENTOR,
        kind: CounterKind::PlusOne,
        count: 0,
    }),
])];

const GNARLID_COLONY: &[Scenario] =
    &[
        Scenario::new("a kicked Gnarlid Colony spends enough for Wandertale Mentor")
            .interaction(&[names::WANDERTALE_MENTOR])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::WANDERTALE_MENTOR,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[names::GNARLID_COLONY])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: names::GNARLID_COLONY,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::WANDERTALE_MENTOR,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::GNARLID_COLONY,
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
            ]),
    ];

const ENDLESS_ONE: &[Scenario] =
    &[
        Scenario::new("Endless One with X 4 makes Wandertale Mentor expend 4")
            .interaction(&[names::WANDERTALE_MENTOR])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::WANDERTALE_MENTOR,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[names::ENDLESS_ONE])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::ENDLESS_ONE),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 4 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::WANDERTALE_MENTOR,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::ENDLESS_ONE,
                    kind: CounterKind::PlusOne,
                    count: 4,
                }),
            ]),
    ];

const ABSORB_IDENTITY: &[Scenario] =
    &[
        Scenario::new(
            "Absorb Identity bouncing God-Eternal Bontu does not put it into the library",
        )
        .interaction(&[names::GOD_ETERNAL_BONTU])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::GOD_ETERNAL_BONTU],
        )
        .hand(P0, &[names::ABSORB_IDENTITY])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::ABSORB_IDENTITY),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::GOD_ETERNAL_BONTU,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::GOD_ETERNAL_BONTU),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Library,
                card: Some(names::GOD_ETERNAL_BONTU),
                count: 0,
            }),
        ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SOUL_WARDEN, SOUL_WARDEN),
    (names::BLACK_KNIGHT, BLACK_KNIGHT),
    (names::NOXIOUS_GHOUL, NOXIOUS_GHOUL),
    (names::HARMONIC_SLIVER, HARMONIC_SLIVER),
    (names::BATTLE_SLIVER, BATTLE_SLIVER),
    (names::WANDERTALE_MENTOR, WANDERTALE_MENTOR),
    (names::TAIGA, TAIGA),
    (names::DEVKARIN_DISSIDENT, DEVKARIN_DISSIDENT),
    (names::GNARLID_COLONY, GNARLID_COLONY),
    (names::ENDLESS_ONE, ENDLESS_ONE),
    (names::ABSORB_IDENTITY, ABSORB_IDENTITY),
];
