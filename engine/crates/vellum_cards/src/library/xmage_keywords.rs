//! Interactions translated from `XMage`'s keyword ability tests, first part.

use crate::names;
use vellum_card::{Castings, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const KHENRA_ETERNAL: &[Scenario] = &[Scenario::new(
    "Khenra Eternal's afflict makes the defending player lose 1 life when it is blocked",
)
.interaction(&[names::LLANOWAR_ELVES])
.at(1, P0, TurnStep::Upkeep)
.battlefield(P0, &[names::KHENRA_ETERNAL])
.battlefield(P1, &[names::LLANOWAR_ELVES])
.actions(&[
    Action::choose(P0, DecisionKind::Attacker, names::KHENRA_ETERNAL),
    Action::choose(P1, DecisionKind::Blocker, names::LLANOWAR_ELVES),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Life {
        player: P1,
        life: 19,
    }),
])];

const FRONTLINE_DEVASTATOR: &[Scenario] =
    &[
        Scenario::new("Afflict still resolves after Endless Sands exiles the blocked creature")
            .interaction(&[names::ENDLESS_SANDS, names::RUIN_RAT])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::FRONTLINE_DEVASTATOR,
                    names::ENDLESS_SANDS,
                ],
            )
            .battlefield(P1, &[names::RUIN_RAT])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::FRONTLINE_DEVASTATOR),
                Action::pass(P0),
                Action::choose(P1, DecisionKind::Blocker, names::RUIN_RAT),
                Action::activate(P0, names::ENDLESS_SANDS, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::FRONTLINE_DEVASTATOR),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::RUIN_RAT,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
            ]),
    ];

const KILNMOUTH_DRAGON: &[Scenario] = &[
Scenario::new("Kilnmouth Dragon put onto the battlefield by Through the Breach is not amplified with no Dragon left in hand")
    .interaction(&[names::THROUGH_THE_BREACH])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
    .hand(P0, &[names::KILNMOUTH_DRAGON, names::THROUGH_THE_BREACH])
    .actions(&[
        Action::cast(P0, names::THROUGH_THE_BREACH),
        Action::choose(P0, DecisionKind::ChooseUpTo, names::KILNMOUTH_DRAGON),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: names::KILNMOUTH_DRAGON, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: names::KILNMOUTH_DRAGON, token: false, power: 5, toughness: 5 }),
    ]),
Scenario::new("A Clone of Kilnmouth Dragon is amplified by a Dragon card revealed")
    .interaction(&[names::CLONE, names::SHIVAN_DRAGON])
    .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND])
    .hand(P0, &[names::CLONE, names::SHIVAN_DRAGON])
    .battlefield(P1, &[names::KILNMOUTH_DRAGON])
    .actions(&[
        Action::cast(P0, names::CLONE),
        Action::pass(P1),
        Action::choose(P0, DecisionKind::ChooseUpTo, names::KILNMOUTH_DRAGON),
        Action::choose(P0, DecisionKind::ChooseUpTo, names::SHIVAN_DRAGON),
        Action::assert(Assertion::Pt { player: P0, card: names::KILNMOUTH_DRAGON, token: false, power: 8, toughness: 8 }),
    ]),
];

const ARCANUM_WINGS: &[Scenario] =
    &[
        Scenario::new("Arcanum Wings swaps for Eldrazi Conscription on the creature it enchants")
            .interaction(&[names::ELDRAZI_CONSCRIPTION, names::SILVERCOAT_LION])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::SILVERCOAT_LION,
                ],
            )
            .hand(P0, &[names::ARCANUM_WINGS, names::ELDRAZI_CONSCRIPTION])
            .actions(&[
                Action::cast(P0, names::ARCANUM_WINGS),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, names::ARCANUM_WINGS, 2),
                Action::choose(P0, DecisionKind::ChooseUpTo, names::ELDRAZI_CONSCRIPTION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::ARCANUM_WINGS),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::ELDRAZI_CONSCRIPTION,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::SILVERCOAT_LION,
                    token: false,
                    power: 12,
                    toughness: 12,
                }),
            ]),
    ];

const MIRROR_SHIELD_HOPLITE: &[Scenario] = &[
Scenario::new("Mirror-Shield Hoplite copies the backup trigger that targets it and keeps its counters when the source dies")
    .interaction(&[names::ENDURING_BONDWARDEN, names::MURDER])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::MIRROR_SHIELD_HOPLITE, names::PLAINS, names::SWAMP, names::SWAMP, names::SWAMP])
    .hand(P0, &[names::ENDURING_BONDWARDEN, names::MURDER])
    .actions(&[
        Action::cast(P0, names::ENDURING_BONDWARDEN),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Target, names::MIRROR_SHIELD_HOPLITE),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Target, names::ENDURING_BONDWARDEN),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, names::MURDER),
        Action::choose(P0, DecisionKind::Target, names::ENDURING_BONDWARDEN),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Pt { player: P0, card: names::MIRROR_SHIELD_HOPLITE, token: false, power: 4, toughness: 4 }),
    ]),
];

const STREETWISE_NEGOTIATOR: &[Scenario] = &[Scenario::new(
    "Backup gives a creature the Negotiator's ability to assign damage by toughness",
)
.interaction(&[names::AIR_CULT_ELEMENTAL])
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[names::AIR_CULT_ELEMENTAL, names::FOREST, names::FOREST],
)
.hand(P0, &[names::STREETWISE_NEGOTIATOR])
.library(
    P0,
    &[
        "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
        "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
        "Island", "Island",
    ],
)
.library(
    P1,
    &[
        "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
        "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
        "Island", "Island",
    ],
)
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P0, names::STREETWISE_NEGOTIATOR),
    Action::choose(P0, DecisionKind::Target, names::AIR_CULT_ELEMENTAL),
    Action::choose(P0, DecisionKind::Attacker, names::AIR_CULT_ELEMENTAL),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Life {
        player: P1,
        life: 14,
    }),
    Action::pass(P0),
    Action::pass(P1),
    Action::pass(P1),
    Action::pass(P0),
    Action::choose(P0, DecisionKind::Attacker, names::AIR_CULT_ELEMENTAL),
    Action::choose(P0, DecisionKind::Attacker, names::STREETWISE_NEGOTIATOR),
    Action::AdvanceTo {
        turn: 3,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Life {
        player: P1,
        life: 9,
    }),
])];

const TROUBLEMAKER_OUPHE: &[Scenario] = &[
    Scenario::new("A flickered Troublemaker Ouphe is no longer bargained")
        .interaction(&[
            names::AESTHIR_GLIDER,
            names::CLOUDSHIFT,
            names::SAVANNAH,
            names::STONE_GOLEM,
        ])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::SAVANNAH,
                names::SAVANNAH,
                names::SAVANNAH,
                names::AESTHIR_GLIDER,
            ],
        )
        .hand(P0, &[names::TROUBLEMAKER_OUPHE, names::CLOUDSHIFT])
        .battlefield(P1, &[names::AESTHIR_GLIDER, names::STONE_GOLEM])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::TROUBLEMAKER_OUPHE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Action::choose(P0, DecisionKind::Target, names::AESTHIR_GLIDER),
            Action::pass(P0),
            Action::cast(P0, names::CLOUDSHIFT),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::AESTHIR_GLIDER,
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::AESTHIR_GLIDER),
                count: 1,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::STONE_GOLEM,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(names::STONE_GOLEM),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::AESTHIR_GLIDER),
                count: 1,
            }),
        ]),
    Scenario::new("Troublemaker Ouphe that was not bargained exiles nothing")
        .interaction(&[names::AESTHIR_GLIDER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::FOREST, names::FOREST, names::AESTHIR_GLIDER])
        .hand(P0, &[names::TROUBLEMAKER_OUPHE])
        .battlefield(P1, &[names::AESTHIR_GLIDER])
        .actions(&[
            Action::cast(P0, names::TROUBLEMAKER_OUPHE),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::AESTHIR_GLIDER,
                count: 1,
            }),
        ]),
];

const HAMLET_GLUTTON: &[Scenario] =
    &[
        Scenario::new("Hamlet Glutton can be bargained with an artifact cast first")
            .interaction(&[names::DARKSTEEL_RELIC])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[names::HAMLET_GLUTTON, names::DARKSTEEL_RELIC])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: names::HAMLET_GLUTTON,
                    available: true,
                }),
                Action::cast(P0, names::DARKSTEEL_RELIC),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: names::HAMLET_GLUTTON,
                    available: true,
                }),
                Action::Cast {
                    player: P0,
                    card: names::HAMLET_GLUTTON,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::FOREST,
                    count: 5,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::FOREST,
                    count: 0,
                }),
            ]),
    ];

const ELVISH_FURY: &[Scenario] = &[
    Scenario::new("A bought back Elvish Fury that fizzles goes to the graveyard")
        .interaction(&[names::BOOMERANG, names::SILVERCOAT_LION])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SILVERCOAT_LION,
            ],
        )
        .hand(P0, &[names::ELVISH_FURY])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::BOOMERANG])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::ELVISH_FURY,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Action::cast(P1, names::BOOMERANG),
            Action::choose(P1, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::BOOMERANG),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::SILVERCOAT_LION),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::ELVISH_FURY),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::ELVISH_FURY),
                count: 1,
            }),
        ]),
    Scenario::new("A bought back Elvish Fury that is countered goes to the graveyard")
        .interaction(&[names::SILVERCOAT_LION])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SILVERCOAT_LION,
            ],
        )
        .hand(P0, &[names::ELVISH_FURY])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::ELVISH_FURY,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Action::cast(P1, names::COUNTERSPELL),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::COUNTERSPELL),
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::SILVERCOAT_LION,
                token: false,
                power: 2,
                toughness: 2,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::ELVISH_FURY),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::ELVISH_FURY),
                count: 1,
            }),
        ]),
];

const MISTBIND_CLIQUE: &[Scenario] =
    &[
        Scenario::new("Mistbind Clique champions a Faerie and taps the targeted player's lands")
            .interaction(&[names::ZEPHYR_SPRITE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ZEPHYR_SPRITE,
                ],
            )
            .hand(P0, &[names::MISTBIND_CLIQUE])
            .battlefield(
                P1,
                &[names::PLAINS, names::PLAINS, names::PLAINS, names::PLAINS],
            )
            .actions(&[
                Action::cast(P0, names::MISTBIND_CLIQUE),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::MISTBIND_CLIQUE,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::ZEPHYR_SPRITE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::ZEPHYR_SPRITE),
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::PLAINS,
                    count: 4,
                }),
            ]),
    ];

const NAMELESS_INVERSION: &[Scenario] =
    &[
        Scenario::new("A changeling that loses all creature types no longer gets a Goblin bonus")
            .interaction(&[names::GAME_TRAIL_CHANGELING, names::GOBLIN_CHIEFTAIN])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::GAME_TRAIL_CHANGELING,
                    names::GOBLIN_CHIEFTAIN,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::NAMELESS_INVERSION])
            .actions(&[
                Action::cast(P0, names::NAMELESS_INVERSION),
                Action::choose(P0, DecisionKind::Target, names::GAME_TRAIL_CHANGELING),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::GAME_TRAIL_CHANGELING,
                    token: false,
                    power: 7,
                    toughness: 1,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::GAME_TRAIL_CHANGELING,
                    subtype: vellum_card::Subtype::Shapeshifter,
                    has: false,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::GAME_TRAIL_CHANGELING),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(18_432),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((7, 1)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::GAME_TRAIL_CHANGELING),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(18_432),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((7, 1)),
                    },
                }),
            ]),
    ];

const MERFOLK_TRICKSTER: &[Scenario] =
    &[
        Scenario::new("A changeling that loses its abilities keeps every creature type")
            .interaction(&[names::GAME_TRAIL_CHANGELING])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::ISLAND, names::ISLAND])
            .hand(P0, &[names::MERFOLK_TRICKSTER])
            .battlefield(P1, &[names::GAME_TRAIL_CHANGELING])
            .actions(&[
                Action::cast(P0, names::MERFOLK_TRICKSTER),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::GAME_TRAIL_CHANGELING,
                    count: 1,
                }),
                Action::assert(Assertion::Subtype {
                    player: P1,
                    card: names::GAME_TRAIL_CHANGELING,
                    subtype: vellum_card::Subtype::Goblin,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P1,
                    card: names::GAME_TRAIL_CHANGELING,
                    subtype: vellum_card::Subtype::Elf,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P1,
                    card: names::GAME_TRAIL_CHANGELING,
                    subtype: vellum_card::Subtype::Shapeshifter,
                    has: true,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P1,
                        name: Some(names::GAME_TRAIL_CHANGELING),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: true,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((4, 4)),
                    },
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::KHENRA_ETERNAL, KHENRA_ETERNAL),
    (names::FRONTLINE_DEVASTATOR, FRONTLINE_DEVASTATOR),
    (names::KILNMOUTH_DRAGON, KILNMOUTH_DRAGON),
    (names::ARCANUM_WINGS, ARCANUM_WINGS),
    (names::MIRROR_SHIELD_HOPLITE, MIRROR_SHIELD_HOPLITE),
    (names::STREETWISE_NEGOTIATOR, STREETWISE_NEGOTIATOR),
    (names::TROUBLEMAKER_OUPHE, TROUBLEMAKER_OUPHE),
    (names::HAMLET_GLUTTON, HAMLET_GLUTTON),
    (names::ELVISH_FURY, ELVISH_FURY),
    (names::MISTBIND_CLIQUE, MISTBIND_CLIQUE),
    (names::NAMELESS_INVERSION, NAMELESS_INVERSION),
    (names::MERFOLK_TRICKSTER, MERFOLK_TRICKSTER),
];
