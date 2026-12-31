//! Interactions translated from `XMage`'s trigger tests: returns, shuffles and copies.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

const MOLTEN_RAIN: &[Scenario] =
    &[
        Scenario::new("Sacred Ground returns a land that Molten Rain destroyed")
            .interaction(&[names::KABIRA_CROSSROADS, names::SACRED_GROUND])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
            .hand(P0, &[names::MOLTEN_RAIN])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SACRED_GROUND, names::PLAINS])
            .hand(P1, &[names::KABIRA_CROSSROADS])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::PlayLand {
                    player: P1,
                    card: names::KABIRA_CROSSROADS,
                },
                Action::cast(P0, names::MOLTEN_RAIN),
                Action::choose(P0, DecisionKind::Target, names::KABIRA_CROSSROADS),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::MOLTEN_RAIN),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::KABIRA_CROSSROADS,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 22,
                }),
            ]),
    ];

const KABIRA_CROSSROADS: &[Scenario] =
    &[
        Scenario::new("Sacred Ground returns a land sacrificed to Smallpox")
            .interaction(&[names::SACRED_GROUND, names::SMALLPOX])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
            .hand(P0, &[names::SMALLPOX])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SACRED_GROUND])
            .hand(P1, &[names::KABIRA_CROSSROADS])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::PlayLand {
                    player: P1,
                    card: names::KABIRA_CROSSROADS,
                },
                Action::cast(P0, names::SMALLPOX),
                Action::choose(P0, DecisionKind::ChooseObject, names::SWAMP),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SMALLPOX),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::KABIRA_CROSSROADS,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 23,
                }),
            ]),
    ];

const KNOWLEDGE_EXPLOITATION: &[Scenario] = &[Scenario::new(
    "Widespread Panic ignores a shuffle of the opponent's library by Knowledge Exploitation",
)
.interaction(&[names::SILVERCOAT_LION, names::WIDESPREAD_PANIC])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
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
        names::MOUNTAIN,
    ],
)
.hand(
    P0,
    &[names::WIDESPREAD_PANIC, names::KNOWLEDGE_EXPLOITATION],
)
.library(P0, &[names::ISLAND; 20])
.hand(P1, &[names::SILVERCOAT_LION])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::WIDESPREAD_PANIC),
    Action::cast(P0, names::KNOWLEDGE_EXPLOITATION),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::WIDESPREAD_PANIC,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::KNOWLEDGE_EXPLOITATION),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: Some(names::SILVERCOAT_LION),
        count: 1,
    }),
])];

const HANGARBACK_WALKER: &[Scenario] =
    &[
        Scenario::new("Silkwrap exiles Hangarback Walker without it dying")
            .interaction(&[names::SILKWRAP])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                    names::WASTES,
                ],
            )
            .hand(P0, &[names::HANGARBACK_WALKER])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::PLAINS, names::PLAINS])
            .hand(P1, &[names::SILKWRAP])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::HANGARBACK_WALKER),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 4 }),
                Action::cast(P1, names::SILKWRAP),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::SILKWRAP,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::HANGARBACK_WALKER,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::HANGARBACK_WALKER),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::HANGARBACK_WALKER),
                    count: 0,
                }),
            ]),
    ];

const SUNSCORCH_REGENT: &[Scenario] =
    &[
        Scenario::new("Sunscorch Regent grows when the opponent casts Lightning Bolt")
            .interaction(&[names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::SUNSCORCH_REGENT])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, names::LIGHTNING_BOLT),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::SUNSCORCH_REGENT,
                    token: false,
                    power: 5,
                    toughness: 4,
                }),
            ]),
    ];

const WILD_DEFIANCE: &[Scenario] =
    &[
        Scenario::new("Wild Defiance pumps Spellskite when it takes Flame Slash's target")
            .interaction(&[names::FLAME_SLASH, names::SPELLSKITE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::MOUNTAIN])
            .hand(P0, &[names::FLAME_SLASH])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::WILD_DEFIANCE, names::SPELLSKITE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::FLAME_SLASH),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::FLAME_SLASH),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::SPELLSKITE,
                    token: false,
                    power: 3,
                    toughness: 7,
                }),
            ]),
    ];

const NAVIGATORS_COMPASS: &[Scenario] = &[Scenario::new(
    "The Sixth Doctor's once-each-turn copy triggers once for two Navigator's Compasses",
)
.interaction(&[names::CLARA_OSWALD, names::THE_SIXTH_DOCTOR])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[names::THE_SIXTH_DOCTOR, names::CLARA_OSWALD, names::WASTES],
)
.hand(P0, &[names::NAVIGATORS_COMPASS])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::NAVIGATORS_COMPASS),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Life {
        player: P0,
        life: 26,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::NAVIGATORS_COMPASS,
        count: 2,
    }),
])];

const AJANIS_WELCOME: &[Scenario] =
    &[
        Scenario::new("Tuvasa draws once though Ajani's Welcome and Burgeoning are enchantments")
            .interaction(&[names::BURGEONING, names::TUVASA_THE_SUNLIT])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::ISLAND,
                    names::FOREST,
                    names::TUVASA_THE_SUNLIT,
                ],
            )
            .hand(P0, &[names::BURGEONING, names::AJANIS_WELCOME])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::BURGEONING),
                Action::cast(P0, names::AJANIS_WELCOME),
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
            ]),
    ];

const COUNTERSPELL: &[Scenario] = &[Scenario::new(
    "countering Ulamog still shuffles nothing back since it never reached the battlefield",
)
.interaction(&[names::ULAMOG_THE_INFINITE_GYRE])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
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
    ],
)
.hand(P0, &[names::ULAMOG_THE_INFINITE_GYRE])
.library(P0, &[names::ISLAND; 20])
.battlefield(P1, &[names::ISLAND, names::ISLAND])
.hand(P1, &[names::COUNTERSPELL])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::ULAMOG_THE_INFINITE_GYRE),
    Action::choose(P0, DecisionKind::Target, names::ISLAND),
    Action::cast(P1, names::COUNTERSPELL),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: Some(names::ULAMOG_THE_INFINITE_GYRE),
        count: 0,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::ULAMOG_THE_INFINITE_GYRE,
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::COUNTERSPELL),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::ISLAND,
        count: 1,
    }),
])];

const CONTROL_MAGIC: &[Scenario] =
    &[
        Scenario::new("Kozilek under Control Magic dies and shuffles its owner's graveyard")
            .interaction(&[
                names::KOZILEK_BUTCHER_OF_TRUTH,
                names::SILVERCOAT_LION,
                names::UNHOLY_HUNGER,
            ])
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
                ],
            )
            .hand(P0, &[names::KOZILEK_BUTCHER_OF_TRUTH, names::UNHOLY_HUNGER])
            .graveyard(P0, &[names::SILVERCOAT_LION])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
            )
            .hand(P1, &[names::CONTROL_MAGIC])
            .graveyard(P1, &[names::SILVERCOAT_LION])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::KOZILEK_BUTCHER_OF_TRUTH),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P1, names::CONTROL_MAGIC),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, names::UNHOLY_HUNGER),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::KOZILEK_BUTCHER_OF_TRUTH,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::KOZILEK_BUTCHER_OF_TRUTH,
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::CONTROL_MAGIC),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::CONTROL_MAGIC),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::KOZILEK_BUTCHER_OF_TRUTH),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::KOZILEK_BUTCHER_OF_TRUTH),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SILVERCOAT_LION),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::UNHOLY_HUNGER),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 4,
                }),
            ]),
    ];

const IXIDRON: &[Scenario] =
    &[
        Scenario::new("a face down Kozilek under Ixidron has no shuffle ability when it dies")
            .interaction(&[names::KOZILEK_BUTCHER_OF_TRUTH, names::WRATH_OF_GOD])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::KOZILEK_BUTCHER_OF_TRUTH,
                ],
            )
            .hand(P0, &[names::IXIDRON])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[names::PLAINS, names::PLAINS, names::PLAINS, names::PLAINS],
            )
            .hand(P1, &[names::WRATH_OF_GOD])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::IXIDRON),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P1, names::WRATH_OF_GOD),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::IXIDRON,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::WRATH_OF_GOD),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 0,
                }),
            ]),
    ];

const GERRARDS_BATTLE_CRY: &[Scenario] = &[Scenario::new(
    "Worldgorger Dragon destroyed by Terror returns what it exiled with Gerrard's Battle Cry",
)
.interaction(&[
    names::SILVERCOAT_LION,
    names::TERROR,
    names::WORLDGORGER_DRAGON,
])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::SILVERCOAT_LION,
        names::GERRARDS_BATTLE_CRY,
    ],
)
.hand(P0, &[names::WORLDGORGER_DRAGON])
.library(P0, &[names::ISLAND; 20])
.battlefield(P1, &[names::SWAMP, names::SWAMP])
.hand(P1, &[names::TERROR])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::pass(P1),
    Action::pass(P1),
    Action::cast(P0, names::WORLDGORGER_DRAGON),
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
    Action::cast(P1, names::TERROR),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 2,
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
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::WORLDGORGER_DRAGON),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::TERROR),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::SILVERCOAT_LION,
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::GERRARDS_BATTLE_CRY,
        count: 1,
    }),
])];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::MOLTEN_RAIN, MOLTEN_RAIN),
    (names::KABIRA_CROSSROADS, KABIRA_CROSSROADS),
    (names::KNOWLEDGE_EXPLOITATION, KNOWLEDGE_EXPLOITATION),
    (names::HANGARBACK_WALKER, HANGARBACK_WALKER),
    (names::SUNSCORCH_REGENT, SUNSCORCH_REGENT),
    (names::WILD_DEFIANCE, WILD_DEFIANCE),
    (names::NAVIGATORS_COMPASS, NAVIGATORS_COMPASS),
    (names::AJANIS_WELCOME, AJANIS_WELCOME),
    (names::COUNTERSPELL, COUNTERSPELL),
    (names::CONTROL_MAGIC, CONTROL_MAGIC),
    (names::IXIDRON, IXIDRON),
    (names::GERRARDS_BATTLE_CRY, GERRARDS_BATTLE_CRY),
];
