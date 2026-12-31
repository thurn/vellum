//! Interactions translated from XMage's single card tests, sets ACR to C18, fourth part.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};

const SPLASH_PORTAL: &[Scenario] = &[Scenario::new(
    "Splash Portal draws a card only when the creature it flickers is one of the listed types",
)
.interaction(&[names::ALANIAS_PATHMAKER])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::ISLAND,
        names::ISLAND,
        names::MEMNITE,
        names::ALANIAS_PATHMAKER,
    ],
)
.hand(P0, &[names::SPLASH_PORTAL, names::SPLASH_PORTAL])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::SPLASH_PORTAL),
    Action::choose(P0, DecisionKind::Target, names::MEMNITE),
    Action::cast(P0, names::SPLASH_PORTAL),
    Action::choose(P0, DecisionKind::Target, names::ALANIAS_PATHMAKER),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: None,
        count: 1,
    }),
])];

const STARSEER_MENTOR: &[Scenario] = &[
    Scenario::new("Starseer Mentor triggers after life gained from Angel of Mercy")
        .interaction(&[names::ANGEL_OF_MERCY])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::STARSEER_MENTOR,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::ANGEL_OF_MERCY])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::cast(P0, names::ANGEL_OF_MERCY),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
        ]),
    Scenario::new("Starseer Mentor triggers after life lost to Serpent Warrior")
        .interaction(&[names::SERPENT_WARRIOR])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::STARSEER_MENTOR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::SERPENT_WARRIOR])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::cast(P0, names::SERPENT_WARRIOR),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
        ]),
];

const ELESH_NORN_GRAND_CENOBITE: &[Scenario] =
    &[
        Scenario::new("Rest in Peace exiles the creatures that die to Elesh Norn")
            .interaction(&[names::REST_IN_PEACE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::REST_IN_PEACE,
                ],
            )
            .hand(P0, &[names::ELESH_NORN_GRAND_CENOBITE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::ORNITHOPTER,
                    names::ORNITHOPTER,
                    names::ORNITHOPTER,
                    names::ORNITHOPTER,
                    names::ORNITHOPTER,
                ],
            )
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::ELESH_NORN_GRAND_CENOBITE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: None,
                    count: 5,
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
    ];

const SHIREI_SHIZOS_CARETAKER: &[Scenario] =
    &[
        Scenario::new("Shirei returns a Muck Rats destroyed by Murder at the next end step")
            .interaction(&[names::REST_IN_PEACE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SHIREI_SHIZOS_CARETAKER,
                    names::MUCK_RATS,
                ],
            )
            .hand(P0, &[names::MURDER])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::MURDER),
                Action::choose(P0, DecisionKind::Target, names::MUCK_RATS),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::pass(P0),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SHIREI_SHIZOS_CARETAKER,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::MUCK_RATS,
                    count: 1,
                }),
            ]),
    ];

const BLASTER_COMBAT_DJ: &[Scenario] = &[
    Scenario::new("Blaster converts when a counter is put on it after Lightning Bolt destroys an artifact creature")
        .interaction(&[names::LIGHTNING_BOLT])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::BLASTER_COMBAT_DJ, names::MOUNTAIN])
    .hand(P0, &[names::MEMNITE, names::LIGHTNING_BOLT])
    .library(P0, &[names::ISLAND; 20])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::cast(P0, names::MEMNITE),
        Action::pass(P0),
        Action::cast(P0, names::LIGHTNING_BOLT),
        Action::choose(P0, DecisionKind::Target, names::MEMNITE),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Controls { player: P0, card: names::BLASTER_COMBAT_DJ, count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: names::BLASTER_MORALE_BOOSTER, count: 1 }),
        Action::assert(Assertion::Counters { player: P0, card: names::BLASTER_MORALE_BOOSTER, kind: CounterKind::PlusOne, count: 1 }),
    ]),
];

const PROWL_STOIC_STRATEGIST: &[Scenario] = &[Scenario::new(
    "Prowl exiles a tapped noncreature Smuggler's Copter and its owner may cast it again",
)
.interaction(&[names::SMUGGLERS_COPTER])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(P0, &[names::PROWL_STOIC_STRATEGIST])
.library(P0, &[names::ISLAND; 20])
.permanents(
    P1,
    &[
        Permanent::new(names::SMUGGLERS_COPTER).tapped(),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
    ],
)
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::choose(P0, DecisionKind::Attacker, names::PROWL_STOIC_STRATEGIST),
    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Exile,
        card: Some(names::SMUGGLERS_COPTER),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Exile,
        card: Some(names::SMUGGLERS_COPTER),
        count: 1,
    }),
    Action::pass(P0),
    Action::cast(P1, names::SMUGGLERS_COPTER),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::SMUGGLERS_COPTER,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: None,
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::PROWL_PURSUIT_VEHICLE,
        count: 1,
    }),
])];

const HURKYL_MASTER_WIZARD: &[Scenario] = &[
    Scenario::new("Hurkyl takes a card that shares a type with a noncreature spell cast that turn")
        .interaction(&[names::DARKSTEEL_MONOLITH, names::SOL_RING])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::HURKYL_MASTER_WIZARD, names::ISLAND])
        .hand(P0, &[names::SOL_RING])
        .library(
            P0,
            &[
                names::DARKSTEEL_MONOLITH,
                names::GRIZZLY_BEARS,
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
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::cast(P0, names::SOL_RING),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::choose(P0, DecisionKind::ChooseUpTo, names::DARKSTEEL_MONOLITH),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::DARKSTEEL_MONOLITH),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::GRIZZLY_BEARS),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Library,
                card: Some(names::GRIZZLY_BEARS),
                count: 1,
            }),
        ]),
    Scenario::new("Hurkyl takes nothing when no revealed card shares a type with the spell cast")
        .interaction(&[names::SHOCK, names::SOL_RING])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::HURKYL_MASTER_WIZARD, names::ISLAND])
        .hand(P0, &[names::SOL_RING])
        .library(
            P0,
            &[
                names::GRIZZLY_BEARS,
                names::SHOCK,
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
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::cast(P0, names::SOL_RING),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::Upkeep,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::GRIZZLY_BEARS),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::SHOCK),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Library,
                card: Some(names::GRIZZLY_BEARS),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Library,
                card: Some(names::SHOCK),
                count: 1,
            }),
        ]),
];

const MISHRAS_DOMINATION: &[Scenario] = &[
    Scenario::new("Threaten on a Grizzly Bears enchanted by Mishra's Domination gives its new controller the bonus")
        .interaction(&[names::THREATEN])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
    .hand(P0, &[names::MISHRAS_DOMINATION, names::THREATEN])
    .library(P0, &[names::ISLAND; 20])
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::cast(P0, names::MISHRAS_DOMINATION),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Pt { player: P1, card: names::GRIZZLY_BEARS, token: false, power: 2, toughness: 2 }),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::cast(P0, names::THREATEN),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::assert(Assertion::Pt { player: P0, card: names::GRIZZLY_BEARS, token: false, power: 4, toughness: 4 }),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
    ]),
];

const TITANIA_VOICE_OF_GAEA: &[Scenario] = &[Scenario::new(
    "two Forests milled by Glimpse the Unthinkable trigger Titania for the life gain",
)
.interaction(&[names::GLIMPSE_THE_UNTHINKABLE])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[names::TITANIA_VOICE_OF_GAEA, names::ISLAND, names::SWAMP],
)
.hand(P0, &[names::GLIMPSE_THE_UNTHINKABLE])
.library(P0, &[names::GRIZZLY_BEARS, names::FOREST, names::FOREST])
.actions(&[
    Action::cast(P0, names::GLIMPSE_THE_UNTHINKABLE),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::FOREST),
        count: 2,
    }),
    Action::assert(Assertion::Life {
        player: P0,
        life: 22,
    }),
])];

const JELEVA_NEPHALIAS_SCOURGE: &[Scenario] =
    &[
        Scenario::new("Jeleva exiles from each library even if Murder destroys it in response")
            .interaction(&[names::MURDER])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::SWAMP,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[names::JELEVA_NEPHALIAS_SCOURGE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
            .hand(P1, &[names::MURDER])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::JELEVA_NEPHALIAS_SCOURGE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::cast(P1, names::MURDER),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::JELEVA_NEPHALIAS_SCOURGE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: None,
                    count: 4,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: None,
                    count: 4,
                }),
            ]),
    ];

const THE_UR_DRAGON: &[Scenario] = &[Scenario::new(
    "The Ur-Dragon draws and puts a permanent onto the battlefield when Dragons attack",
)
.interaction(&[names::DRAGON_HATCHLING])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[names::THE_UR_DRAGON, names::MOUNTAIN, names::MOUNTAIN],
)
.hand(P0, &[names::DRAGON_HATCHLING, names::DRAGON_HATCHLING])
.library(
    P0,
    &[
        names::SILVERCOAT_LION,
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
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::DRAGON_HATCHLING),
    Action::cast(P0, names::DRAGON_HATCHLING),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P1),
    Action::pass(P1),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::choose(P0, DecisionKind::Attacker, names::THE_UR_DRAGON),
    Action::choose(P0, DecisionKind::Attacker, names::DRAGON_HATCHLING),
    Action::choose(P0, DecisionKind::Attacker, names::DRAGON_HATCHLING),
    Action::pass(P0),
    Action::choose(P0, DecisionKind::ChooseUpTo, names::SILVERCOAT_LION),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 3,
        step: TurnStep::EndOfCombat,
    },
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::DRAGON_HATCHLING,
        count: 2,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::SILVERCOAT_LION,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: None,
        count: 3,
    }),
])];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SPLASH_PORTAL, SPLASH_PORTAL),
    (names::STARSEER_MENTOR, STARSEER_MENTOR),
    (names::ELESH_NORN_GRAND_CENOBITE, ELESH_NORN_GRAND_CENOBITE),
    (names::SHIREI_SHIZOS_CARETAKER, SHIREI_SHIZOS_CARETAKER),
    (names::BLASTER_COMBAT_DJ, BLASTER_COMBAT_DJ),
    (names::PROWL_STOIC_STRATEGIST, PROWL_STOIC_STRATEGIST),
    (names::HURKYL_MASTER_WIZARD, HURKYL_MASTER_WIZARD),
    (names::MISHRAS_DOMINATION, MISHRAS_DOMINATION),
    (names::TITANIA_VOICE_OF_GAEA, TITANIA_VOICE_OF_GAEA),
    (names::JELEVA_NEPHALIAS_SCOURGE, JELEVA_NEPHALIAS_SCOURGE),
    (names::THE_UR_DRAGON, THE_UR_DRAGON),
];
