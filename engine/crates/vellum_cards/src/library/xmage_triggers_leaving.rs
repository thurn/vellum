//! Interactions translated from `XMage`'s trigger tests: exiles, combat and destruction.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const JOURNEY_TO_NOWHERE: &[Scenario] =
    &[
        Scenario::new("Disenchant on Journey to Nowhere returns the exiled creature")
            .interaction(&[names::DISENCHANT, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::PLAINS, names::PLAINS])
            .hand(P0, &[names::JOURNEY_TO_NOWHERE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SILVERCOAT_LION, names::PLAINS, names::PLAINS])
            .hand(P1, &[names::DISENCHANT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::JOURNEY_TO_NOWHERE),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, names::DISENCHANT),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::JOURNEY_TO_NOWHERE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::DISENCHANT),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::SILVERCOAT_LION,
                    count: 1,
                }),
            ]),
    ];

const KARDUR_DOOMSCOURGE: &[Scenario] = &[
    Scenario::new(
        "a regenerated attacker leaves combat before Kardur's death trigger can see it die",
    )
    .interaction(&[
        names::ELVISH_ARCHERS,
        names::REGENERATE,
        names::SERRA_ANGEL,
        names::TERROR,
    ])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            names::KARDUR_DOOMSCOURGE,
            names::ELVISH_ARCHERS,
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
    .hand(P0, &[names::REGENERATE, names::TERROR])
    .library(P0, &[names::ISLAND; 20])
    .battlefield(P1, &[names::SERRA_ANGEL])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, names::REGENERATE),
        Action::choose(P0, DecisionKind::Target, names::ELVISH_ARCHERS),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, names::ELVISH_ARCHERS),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::choose(P1, DecisionKind::Blocker, names::SERRA_ANGEL),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, names::TERROR),
        Action::choose(P0, DecisionKind::Target, names::ELVISH_ARCHERS),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(names::ELVISH_ARCHERS),
            count: 1,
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
    Scenario::new("Kardur drains when an attacking Elvish Archers dies")
        .interaction(&[names::ELVISH_ARCHERS, names::SERRA_ANGEL])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::KARDUR_DOOMSCOURGE, names::ELVISH_ARCHERS])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::SERRA_ANGEL])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::choose(P0, DecisionKind::Attacker, names::ELVISH_ARCHERS),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::choose(P1, DecisionKind::Blocker, names::SERRA_ANGEL),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::ELVISH_ARCHERS),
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

const KITHKIN_MOURNCALLER: &[Scenario] =
    &[
        Scenario::new("Kithkin Mourncaller draws when an attacking Elf dies")
            .interaction(&[
                names::ELVISH_ARCHERS,
                names::PEARLED_UNICORN,
                names::RUNECLAW_BEAR,
                names::SERRA_ANGEL,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::KITHKIN_MOURNCALLER,
                    names::ELVISH_ARCHERS,
                    names::PEARLED_UNICORN,
                ],
            )
            .library(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .battlefield(P1, &[names::SERRA_ANGEL, names::RUNECLAW_BEAR])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, names::ELVISH_ARCHERS),
                Action::choose(P0, DecisionKind::Attacker, names::PEARLED_UNICORN),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::choose(P1, DecisionKind::Blocker, names::SERRA_ANGEL),
                Action::choose(P1, DecisionKind::BlockTarget, names::ELVISH_ARCHERS),
                Action::choose(P1, DecisionKind::Blocker, names::RUNECLAW_BEAR),
                Action::choose(P1, DecisionKind::BlockTarget, names::PEARLED_UNICORN),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::ELVISH_ARCHERS),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::PEARLED_UNICORN),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];

const KARMIC_JUSTICE: &[Scenario] =
    &[
        Scenario::new("Karmic Justice destroys a permanent after Naturalize destroys it")
            .interaction(&[names::NATURALIZE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::KARMIC_JUSTICE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::FOREST, names::FOREST])
            .hand(P1, &[names::NATURALIZE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, names::NATURALIZE),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::NATURALIZE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::KARMIC_JUSTICE),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::FOREST,
                    count: 1,
                }),
            ]),
    ];

const FIRST_RESPONSE: &[Scenario] = &[Scenario::new(
    "Karmic Justice triggers for each permanent Planar Cleansing destroys with it",
)
.interaction(&[names::KARMIC_JUSTICE, names::PLANAR_CLEANSING])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[
        names::FIRST_RESPONSE,
        names::FIRST_RESPONSE,
        names::KARMIC_JUSTICE,
    ],
)
.library(P0, &[names::ISLAND; 20])
.battlefield(
    P1,
    &[
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::MOUNTAIN,
        names::SWAMP,
    ],
)
.hand(P1, &[names::PLANAR_CLEANSING])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P1, names::PLANAR_CLEANSING),
    Action::choose(P0, DecisionKind::TriggerOrder, names::KARMIC_JUSTICE),
    Action::choose(P0, DecisionKind::Target, names::PLAINS),
    Action::choose(P0, DecisionKind::TriggerOrder, names::KARMIC_JUSTICE),
    Action::choose(P0, DecisionKind::Target, names::SWAMP),
    Action::choose(P0, DecisionKind::Target, names::MOUNTAIN),
    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::PLANAR_CLEANSING),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::KARMIC_JUSTICE),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::FIRST_RESPONSE),
        count: 2,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::MOUNTAIN),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::SWAMP),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::PLAINS),
        count: 1,
    }),
])];

const ALESHA_WHO_SMILES_AT_DEATH: &[Scenario] = &[Scenario::new(
    "Alesha returning Master of Cruelties attacking does not set the player's life to 1",
)
.interaction(&[names::MASTER_OF_CRUELTIES, names::SILVERCOAT_LION])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(P0, &[names::SILVERCOAT_LION])
.library(P0, &[names::ISLAND; 20])
.battlefield(
    P1,
    &[
        names::ALESHA_WHO_SMILES_AT_DEATH,
        names::PLAINS,
        names::PLAINS,
    ],
)
.graveyard(P1, &[names::MASTER_OF_CRUELTIES])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P1),
    Action::choose(
        P1,
        DecisionKind::Attacker,
        names::ALESHA_WHO_SMILES_AT_DEATH,
    ),
    Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
    Action::choose(P0, DecisionKind::Blocker, names::SILVERCOAT_LION),
    Action::choose(P0, DecisionKind::BlockTarget, names::MASTER_OF_CRUELTIES),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::MASTER_OF_CRUELTIES,
        count: 1,
    }),
    Action::assert(Assertion::Tapped {
        player: P1,
        card: names::MASTER_OF_CRUELTIES,
        count: 1,
    }),
    Action::assert(Assertion::Tapped {
        player: P1,
        card: names::ALESHA_WHO_SMILES_AT_DEATH,
        count: 1,
    }),
    Action::assert(Assertion::Life {
        player: P0,
        life: 17,
    }),
    Action::assert(Assertion::Life {
        player: P1,
        life: 20,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::SILVERCOAT_LION),
        count: 1,
    }),
])];

const NATURALIZE: &[Scenario] =
    &[
        Scenario::new("Naturalize on Oblivion Ring returns the exiled Craw Wurm")
            .interaction(&[names::CRAW_WURM, names::OBLIVION_RING])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
            .hand(P0, &[names::OBLIVION_RING])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::CRAW_WURM, names::FOREST, names::FOREST])
            .hand(P1, &[names::NATURALIZE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::OBLIVION_RING),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, names::NATURALIZE),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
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
                    card: names::OBLIVION_RING,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::CRAW_WURM,
                    count: 1,
                }),
            ]),
    ];

const OBLIVION_RING: &[Scenario] =
    &[
        Scenario::new("Revoke Existence exiling Oblivion Ring returns the exiled Craw Wurm")
            .interaction(&[names::CRAW_WURM, names::REVOKE_EXISTENCE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
            .hand(P0, &[names::OBLIVION_RING])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::CRAW_WURM,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P1, &[names::REVOKE_EXISTENCE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::OBLIVION_RING),
                Action::cast(P1, names::REVOKE_EXISTENCE),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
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
                    card: names::OBLIVION_RING,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::CRAW_WURM,
                    count: 1,
                }),
            ]),
    ];

const HANGARBACK_WALKER: &[Scenario] =
    &[
        Scenario::new("Oblivion Ring destroyed returns Hangarback Walker without its counters")
            .interaction(&[names::NATURALIZE, names::OBLIVION_RING])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[names::FOREST, names::FOREST, names::FOREST, names::FOREST],
            )
            .hand(P0, &[names::HANGARBACK_WALKER, names::NATURALIZE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
            .hand(P1, &[names::OBLIVION_RING])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::HANGARBACK_WALKER),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 2 }),
                Action::cast(P1, names::OBLIVION_RING),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::NATURALIZE),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::OBLIVION_RING,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::OBLIVION_RING),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::HANGARBACK_WALKER,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::HANGARBACK_WALKER),
                    count: 1,
                }),
            ]),
    ];

const OBSTINATE_BALOTH: &[Scenario] =
    &[
        Scenario::new("Obstinate Baloth enters and gains life when Raven's Crime discards it")
            .interaction(&[names::RAVENS_CRIME])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SWAMP])
            .hand(P0, &[names::RAVENS_CRIME])
            .library(P0, &[names::ISLAND; 20])
            .hand(P1, &[names::OBSTINATE_BALOTH])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::RAVENS_CRIME),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::RAVENS_CRIME),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::OBSTINATE_BALOTH,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 24,
                }),
            ]),
    ];

const CARRION_FEEDER: &[Scenario] = &[
    Scenario::new("Resurrection Orb returns the creature it equipped when Carrion Feeder eats it")
        .interaction(&[names::LONE_MISSIONARY, names::RESURRECTION_ORB])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::RESURRECTION_ORB,
                names::LONE_MISSIONARY,
                names::CARRION_FEEDER,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, names::RESURRECTION_ORB, 2),
            Action::choose(P0, DecisionKind::Target, names::LONE_MISSIONARY),
            Action::pass(P0),
            Action::activate(P0, names::CARRION_FEEDER, 1),
            Action::choose(P0, DecisionKind::ChooseObject, names::LONE_MISSIONARY),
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
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 24,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::LONE_MISSIONARY,
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::CARRION_FEEDER,
                token: false,
                power: 2,
                toughness: 2,
            }),
        ]),
    Scenario::new("Resurrection Orb does not return a creature that left the graveyard first")
        .interaction(&[
            names::CRYPT_CREEPER,
            names::LONE_MISSIONARY,
            names::RESURRECTION_ORB,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::RESURRECTION_ORB,
                names::LONE_MISSIONARY,
                names::CARRION_FEEDER,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::CRYPT_CREEPER])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, names::RESURRECTION_ORB, 2),
            Action::choose(P0, DecisionKind::Target, names::LONE_MISSIONARY),
            Action::pass(P0),
            Action::activate(P0, names::CARRION_FEEDER, 1),
            Action::choose(P0, DecisionKind::ChooseObject, names::LONE_MISSIONARY),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::pass(P1),
            Action::pass(P0),
            Action::activate(P1, names::CRYPT_CREEPER, 0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(names::LONE_MISSIONARY),
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::CARRION_FEEDER,
                token: false,
                power: 2,
                toughness: 2,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::CRYPT_CREEPER),
                count: 1,
            }),
        ]),
];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::JOURNEY_TO_NOWHERE, JOURNEY_TO_NOWHERE),
    (names::KARDUR_DOOMSCOURGE, KARDUR_DOOMSCOURGE),
    (names::KITHKIN_MOURNCALLER, KITHKIN_MOURNCALLER),
    (names::KARMIC_JUSTICE, KARMIC_JUSTICE),
    (names::FIRST_RESPONSE, FIRST_RESPONSE),
    (
        names::ALESHA_WHO_SMILES_AT_DEATH,
        ALESHA_WHO_SMILES_AT_DEATH,
    ),
    (names::NATURALIZE, NATURALIZE),
    (names::OBLIVION_RING, OBLIVION_RING),
    (names::HANGARBACK_WALKER, HANGARBACK_WALKER),
    (names::OBSTINATE_BALOTH, OBSTINATE_BALOTH),
    (names::CARRION_FEEDER, CARRION_FEEDER),
];
