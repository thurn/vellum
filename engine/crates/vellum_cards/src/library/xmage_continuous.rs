//! Interactions translated from XMage's tests of continuous effects: boosts, prevention
//! and the rest that don't change what a permanent is.

use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

use crate::names;
use vellum_scenario_types::SnapshotRef;

const ALMS_BEAST: &[Scenario] =
    &[
        Scenario::new("a creature loses Alms Beast's lifelink once combat with it is over")
            .interaction(&[names::ROOTWATER_HUNTER, names::SHIELDED_PASSAGE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::ROOTWATER_HUNTER, names::PLAINS])
            .hand(P0, &[names::SHIELDED_PASSAGE])
            .battlefield(P1, &[names::ALMS_BEAST])
            .actions(&[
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
                Action::choose(P1, DecisionKind::Attacker, names::ALMS_BEAST),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Blocker, names::ROOTWATER_HUNTER),
                Action::cast(P0, names::SHIELDED_PASSAGE),
                Action::choose(P0, DecisionKind::Target, names::ROOTWATER_HUNTER),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::activate(P0, names::ROOTWATER_HUNTER, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SHIELDED_PASSAGE),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::ROOTWATER_HUNTER,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 21,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
            ]),
    ];

const ANGEL_OF_JUBILATION: &[Scenario] = &[
    Scenario::new("Angel of Jubilation boosts a nonblack creature and not a black one")
        .interaction(&[names::CORPSE_TRADERS, names::DEVOUT_CHAPLAIN])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::ANGEL_OF_JUBILATION,
                names::DEVOUT_CHAPLAIN,
                names::CORPSE_TRADERS,
            ],
        )
        .actions(&[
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
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::ANGEL_OF_JUBILATION,
                token: false,
                power: 3,
                toughness: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DEVOUT_CHAPLAIN,
                token: false,
                power: 3,
                toughness: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::CORPSE_TRADERS,
                token: false,
                power: 3,
                toughness: 3,
            }),
        ]),
    Scenario::new(
        "under Angel of Jubilation an opponent can't sacrifice a creature to pump Nantuko Husk",
    )
    .interaction(&[names::CORPSE_TRADERS, names::NANTUKO_HUSK])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::ANGEL_OF_JUBILATION])
    .battlefield(P1, &[names::NANTUKO_HUSK, names::CORPSE_TRADERS])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Pt {
            player: P1,
            card: names::NANTUKO_HUSK,
            token: false,
            power: 2,
            toughness: 2,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: names::CORPSE_TRADERS,
            count: 1,
        }),
    ]),
    Scenario::new("under Angel of Jubilation Children of Korlis can't sacrifice itself")
        .interaction(&[names::CHILDREN_OF_KORLIS])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ANGEL_OF_JUBILATION])
        .battlefield(P1, &[names::CHILDREN_OF_KORLIS])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::CHILDREN_OF_KORLIS,
                count: 1,
            }),
        ]),
];

const VERDELOTH_THE_ANCIENT: &[Scenario] =
    &[
        Scenario::new("Verdeloth boosts a Treefolk and itself only once over")
            .interaction(&[names::HEARTWOOD_TREEFOLK])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[names::VERDELOTH_THE_ANCIENT, names::HEARTWOOD_TREEFOLK],
            )
            .battlefield(P1, &[names::HEARTWOOD_TREEFOLK])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::VERDELOTH_THE_ANCIENT,
                    token: false,
                    power: 4,
                    toughness: 7,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::HEARTWOOD_TREEFOLK,
                    token: false,
                    power: 4,
                    toughness: 5,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::HEARTWOOD_TREEFOLK,
                    token: false,
                    power: 4,
                    toughness: 5,
                }),
            ]),
    ];

const TRIBAL_UNITY: &[Scenario] = &[
    Scenario::new("Tribal Unity boosts Akki Blizzard-Herder by X")
        .interaction(&[names::AKKI_BLIZZARD_HERDER, names::BLOOM_TENDER])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::AKKI_BLIZZARD_HERDER,
                names::BLOOM_TENDER,
            ],
        )
        .hand(P0, &[names::TRIBAL_UNITY])
        .battlefield(P1, &[names::AKKI_BLIZZARD_HERDER, names::BLOOM_TENDER])
        .actions(&[
            Action::cast(P0, names::TRIBAL_UNITY),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 2 }),
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Elf" }),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::AKKI_BLIZZARD_HERDER,
                token: false,
                power: 1,
                toughness: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::BLOOM_TENDER,
                token: false,
                power: 3,
                toughness: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P1,
                card: names::AKKI_BLIZZARD_HERDER,
                token: false,
                power: 1,
                toughness: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P1,
                card: names::BLOOM_TENDER,
                token: false,
                power: 3,
                toughness: 3,
            }),
        ]),
];

const COAT_OF_ARMS: &[Scenario] =
    &[
        Scenario::new("Coat of Arms counts changelings, animated lands and crewed Vehicles")
            .interaction(&[
                names::LORD_OF_ATLANTIS,
                names::LORD_OF_THE_UNREAL,
                names::MUTAVAULT,
                names::SMUGGLERS_COPTER,
                names::WOODLAND_CHANGELING,
                names::MISTFORM_ULTIMUS,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::MISTFORM_ULTIMUS,
                    names::COAT_OF_ARMS,
                    names::LORD_OF_ATLANTIS,
                    names::LORD_OF_THE_UNREAL,
                    names::MUTAVAULT,
                    names::SMUGGLERS_COPTER,
                    names::WOODLAND_CHANGELING,
                    names::WOODLAND_CHANGELING,
                ],
            )
            .actions(&[
                Action::activate(P0, names::MUTAVAULT, 1),
                Action::activate(P0, names::SMUGGLERS_COPTER, 2),
                Action::choose(P0, DecisionKind::ChooseObject, names::MISTFORM_ULTIMUS),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::MISTFORM_ULTIMUS,
                    token: false,
                    power: 10,
                    toughness: 10,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::LORD_OF_ATLANTIS,
                    token: false,
                    power: 6,
                    toughness: 6,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::MUTAVAULT,
                    token: false,
                    power: 9,
                    toughness: 9,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::SMUGGLERS_COPTER,
                    creature: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::SMUGGLERS_COPTER,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
    ];

const QUESTING_BEAST: &[Scenario] = &[
    Scenario::new("Questing Beast's combat damage gets through Bubble Matrix")
        .interaction(&[names::BUBBLE_MATRIX])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::BUBBLE_MATRIX, names::BALDUVIAN_BEARS])
        .battlefield(P1, &[names::QUESTING_BEAST, names::BALDUVIAN_BEARS])
        .library(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .library(
            P1,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .actions(&[
            Action::choose(P0, DecisionKind::Attacker, names::BALDUVIAN_BEARS),
            Action::answer(P1, DecisionKind::Blocker, Pick::Done),
            Action::pass(P1),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, names::BALDUVIAN_BEARS),
            Action::answer(P1, DecisionKind::Attacker, Pick::Done),
            Action::choose(P0, DecisionKind::Blocker, names::BALDUVIAN_BEARS),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 4,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::BALDUVIAN_BEARS,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P1,
                card: names::BALDUVIAN_BEARS,
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 18,
            }),
        ]),
    Scenario::new("Questing Beast's combat damage gets through The One Ring's protection")
        .interaction(&[names::THE_ONE_RING])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P0, &[names::THE_ONE_RING])
        .battlefield(P1, &[names::QUESTING_BEAST])
        .actions(&[
            Action::cast(P0, names::THE_ONE_RING),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P0),
            Action::choose(P1, DecisionKind::Attacker, names::QUESTING_BEAST),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 16,
            }),
        ]),
];

const OPALESCENCE: &[Scenario] = &[Scenario::new(
    "with Enchanted Evening and Opalescence a mana-value-0 land dies as a 0/0 creature",
)
.interaction(&[names::ENCHANTED_EVENING, names::WAR_HORN])
.seed(0)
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
        names::WAR_HORN,
    ],
)
.hand(P0, &[names::OPALESCENCE, names::ENCHANTED_EVENING])
.battlefield(P1, &[names::PLAINS, names::PLAINS])
.actions(&[
    Action::cast(P0, names::OPALESCENCE),
    Action::cast(P0, names::ENCHANTED_EVENING),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::ENCHANTED_EVENING,
        token: false,
        power: 5,
        toughness: 5,
    }),
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::WAR_HORN,
        token: false,
        power: 3,
        toughness: 3,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: "Island",
        count: 0,
    }),
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::PLAINS,
        count: 0,
    }),
])];

const ENSOUL_ARTIFACT: &[Scenario] = &[
    Scenario::new("Ensoul Artifact makes Darksteel Citadel a 5/5 creature")
        .interaction(&[names::DARKSTEEL_CITADEL])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[names::DARKSTEEL_CITADEL, names::ISLAND, names::ISLAND],
        )
        .hand(P0, &[names::ENSOUL_ARTIFACT])
        .actions(&[
            Action::cast(P0, names::ENSOUL_ARTIFACT),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DARKSTEEL_CITADEL),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(0),
                    types: vellum_card::Types(37),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(8192),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((5, 5)),
                },
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::DARKSTEEL_CITADEL,
                creature: true,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DARKSTEEL_CITADEL,
                token: false,
                power: 5,
                toughness: 5,
            }),
        ]),
    Scenario::new("blinking an ensouled Darksteel Citadel ends the 5/5")
        .interaction(&[names::DARKSTEEL_CITADEL, names::MOMENTARY_BLINK])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::DARKSTEEL_CITADEL,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[names::MOMENTARY_BLINK, names::ENSOUL_ARTIFACT])
        .actions(&[
            Action::cast(P0, names::ENSOUL_ARTIFACT),
            Action::pass(P0),
            Action::cast(P0, names::MOMENTARY_BLINK),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::MOMENTARY_BLINK,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::DARKSTEEL_CITADEL,
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DARKSTEEL_CITADEL,
                token: false,
                power: 0,
                toughness: 0,
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::DARKSTEEL_CITADEL,
                creature: false,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DARKSTEEL_CITADEL),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(0),
                    types: vellum_card::Types(33),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(8192),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: None,
                },
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::ENSOUL_ARTIFACT,
                count: 0,
            }),
        ]),
];

const GIDEON_BLACKBLADE: &[Scenario] = &[Scenario::new(
    "Lightning Bolt's damage to Gideon Blackblade is prevented on its controller's turn",
)
.interaction(&[names::LIGHTNING_BOLT])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[names::GIDEON_BLACKBLADE, names::MOUNTAIN, names::MOUNTAIN],
)
.hand(P0, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::GIDEON_BLACKBLADE,
        token: false,
        power: 4,
        toughness: 4,
    }),
    Action::pass(P0),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::choose(P0, DecisionKind::Target, names::GIDEON_BLACKBLADE),
    Action::pass(P0),
    Action::pass(P0),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P0),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::GIDEON_BLACKBLADE,
        token: false,
        power: 4,
        toughness: 4,
    }),
    Action::assert(Assertion::Counters {
        player: P0,
        card: names::GIDEON_BLACKBLADE,
        kind: CounterKind::Loyalty,
        count: 4,
    }),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::PrecombatMain,
    },
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::GIDEON_BLACKBLADE,
        token: false,
        power: 0,
        toughness: 0,
    }),
    Action::pass(P1),
    Action::pass(P0),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::choose(P0, DecisionKind::Target, names::GIDEON_BLACKBLADE),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::GIDEON_BLACKBLADE,
        token: false,
        power: 0,
        toughness: 0,
    }),
    Action::assert(Assertion::Counters {
        player: P0,
        card: names::GIDEON_BLACKBLADE,
        kind: CounterKind::Loyalty,
        count: 1,
    }),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::End,
    },
])];

const GOBLIN_GOLIATH: &[Scenario] =
    &[
        Scenario::new("Goblin Goliath's ability doubles Lightning Bolt's damage")
            .interaction(&[names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::GOBLIN_GOLIATH,
                ],
            )
            .hand(
                P0,
                &[
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                ],
            )
            .battlefield(P1, &[names::BARKTOOTH_WARBEARD])
            .actions(&[
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::GOBLIN_GOLIATH, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::choose(P0, DecisionKind::Target, names::BARKTOOTH_WARBEARD),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 11,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::BARKTOOTH_WARBEARD,
                    count: 1,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 4,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 11,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::BARKTOOTH_WARBEARD),
                    count: 0,
                }),
            ]),
    ];

const IMPRISONED_IN_THE_MOON: &[Scenario] =
    &[
        Scenario::new("an imprisoned Wurmcoil Engine is a land that is not an Urza's piece")
            .interaction(&[
                names::URZAS_POWER_PLANT,
                names::URZAS_TOWER,
                names::WURMCOIL_ENGINE,
                names::BONESPLITTER,
                names::URZAS_MINE,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .hand(P0, &[names::IMPRISONED_IN_THE_MOON])
            .battlefield(
                P1,
                &[
                    names::URZAS_MINE,
                    names::URZAS_TOWER,
                    names::URZAS_POWER_PLANT,
                ],
            )
            .hand(P1, &[names::WURMCOIL_ENGINE, names::BONESPLITTER])
            .actions(&[
                Action::cast(P0, names::IMPRISONED_IN_THE_MOON),
                Action::choose(P0, DecisionKind::Target, names::URZAS_MINE),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P1, names::WURMCOIL_ENGINE),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::CastAvailable {
                    player: P1,
                    zone: Zone::Hand,
                    card: names::BONESPLITTER,
                    available: false,
                }),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::IMPRISONED_IN_THE_MOON,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::WURMCOIL_ENGINE,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::WURMCOIL_ENGINE),
                    count: 0,
                }),
            ]),
    ];

const YAWGMOTHS_WILL: &[Scenario] =
    &[
        Scenario::new("Yawgmoth's Will casts Lightning Bolt and Reviving Dose from the graveyard")
            .interaction(&[
                names::LIGHTNING_BOLT,
                names::REVIVING_DOSE,
                names::CORPSE_TRADERS,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::CORPSE_TRADERS,
                ],
            )
            .hand(P0, &[names::YAWGMOTHS_WILL])
            .graveyard(P0, &[names::SILVERCOAT_LION, names::REVIVING_DOSE])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .actions(&[
                Action::cast(P0, names::YAWGMOTHS_WILL),
                Action::pass(P1),
                Action::cast(P0, names::REVIVING_DOSE),
                Action::pass(P1),
                Action::cast(P0, names::SILVERCOAT_LION),
                Action::pass(P1),
                Action::pass(P0),
                Action::cast(P1, names::LIGHTNING_BOLT),
                Action::choose(P1, DecisionKind::Target, names::SILVERCOAT_LION),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::YAWGMOTHS_WILL),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::YAWGMOTHS_WILL),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::REVIVING_DOSE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::REVIVING_DOSE),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::SILVERCOAT_LION),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ALMS_BEAST, ALMS_BEAST),
    (names::ANGEL_OF_JUBILATION, ANGEL_OF_JUBILATION),
    (names::VERDELOTH_THE_ANCIENT, VERDELOTH_THE_ANCIENT),
    (names::TRIBAL_UNITY, TRIBAL_UNITY),
    (names::COAT_OF_ARMS, COAT_OF_ARMS),
    (names::QUESTING_BEAST, QUESTING_BEAST),
    (names::OPALESCENCE, OPALESCENCE),
    (names::ENSOUL_ARTIFACT, ENSOUL_ARTIFACT),
    (names::GIDEON_BLACKBLADE, GIDEON_BLACKBLADE),
    (names::GOBLIN_GOLIATH, GOBLIN_GOLIATH),
    (names::IMPRISONED_IN_THE_MOON, IMPRISONED_IN_THE_MOON),
    (names::YAWGMOTHS_WILL, YAWGMOTHS_WILL),
];
