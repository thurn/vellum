//! Interactions translated from `XMage`'s trigger tests: deaths.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};

const DARING_DEMOLITION: &[Scenario] = &[Scenario::new(
    "Child of Alara's death destroys Oblivion Ring along with the other nonland permanents",
)
.interaction(&[
    names::CHILD_OF_ALARA,
    names::HILL_GIANT,
    names::MEMNITE,
    names::OBLIVION_RING,
    names::TAMIYO_FIELD_RESEARCHER,
])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[
        names::PLAINS,
        names::PLAINS,
        names::ISLAND,
        names::ISLAND,
        names::FOREST,
        names::FOREST,
        names::HILL_GIANT,
        names::CHILD_OF_ALARA,
    ],
)
.hand(P0, &[names::TAMIYO_FIELD_RESEARCHER])
.library(P0, &[names::ISLAND; 20])
.battlefield(
    P1,
    &[
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::MEMNITE,
    ],
)
.hand(P1, &[names::DARING_DEMOLITION, names::OBLIVION_RING])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P0, names::TAMIYO_FIELD_RESEARCHER),
    Action::pass(P0),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P1, names::OBLIVION_RING),
    Action::choose(P1, DecisionKind::Target, names::TAMIYO_FIELD_RESEARCHER),
    Action::cast(P1, names::DARING_DEMOLITION),
    Action::choose(P1, DecisionKind::Target, names::CHILD_OF_ALARA),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::DARING_DEMOLITION),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::CHILD_OF_ALARA),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::OBLIVION_RING),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::MEMNITE),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::HILL_GIANT),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::TAMIYO_FIELD_RESEARCHER,
        count: 1,
    }),
])];

const ELENDA_THE_DUSK_ROSE: &[Scenario] =
    &[
        Scenario::new("Elenda gets a counter when Lightning Bolt kills another creature")
            .interaction(&[names::LIGHTNING_BOLT, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::SWAMP,
                    names::SWAMP,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[names::LIGHTNING_BOLT, names::ELENDA_THE_DUSK_ROSE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SILVERCOAT_LION])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::ELENDA_THE_DUSK_ROSE),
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
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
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
                    card: names::ELENDA_THE_DUSK_ROSE,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::ELENDA_THE_DUSK_ROSE,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
            ]),
    ];

const INFERNAL_SCARRING: &[Scenario] =
    &[
        Scenario::new("Infernal Scarring draws a card when the enchanted creature dies")
            .interaction(&[names::LIGHTNING_BOLT, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SILVERCOAT_LION,
                    names::SILVERCOAT_LION,
                    names::SILVERCOAT_LION,
                ],
            )
            .hand(P0, &[names::INFERNAL_SCARRING])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::LIGHTNING_BOLT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::INFERNAL_SCARRING),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::cast(P1, names::LIGHTNING_BOLT),
                Action::choose(P1, DecisionKind::Target, names::SILVERCOAT_LION),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::SILVERCOAT_LION),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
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

const BONDED_CONSTRUCT: &[Scenario] = &[
    Scenario::new("Jinxed Ring hurts its controller for each artifact Shatterstorm destroys")
        .interaction(&[names::JINXED_RING, names::SHATTERSTORM])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::JINXED_RING,
                names::BONDED_CONSTRUCT,
                names::BONDED_CONSTRUCT,
            ],
        )
        .hand(P0, &[names::SHATTERSTORM])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::SHATTERSTORM),
            Action::pass(P0),
            Action::choose(P0, DecisionKind::TriggerOrder, names::JINXED_RING),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SHATTERSTORM),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::JINXED_RING),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::BONDED_CONSTRUCT),
                count: 2,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 17,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 20,
            }),
        ]),
    Scenario::new("Jinxed Ring taken with Legerdemain hurts its owner's opponent for Shatterstorm")
        .interaction(&[names::JINXED_RING, names::LEGERDEMAIN, names::SHATTERSTORM])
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
                names::ISLAND,
                names::ISLAND,
                names::JINXED_RING,
            ],
        )
        .hand(P0, &[names::LEGERDEMAIN, names::SHATTERSTORM])
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::BONDED_CONSTRUCT, names::BONDED_CONSTRUCT])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::LEGERDEMAIN),
            Action::choose(P0, DecisionKind::Target, names::JINXED_RING),
            Action::cast(P0, names::SHATTERSTORM),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::TriggerOrder, names::JINXED_RING),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::LEGERDEMAIN),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::SHATTERSTORM),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some(names::JINXED_RING),
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Graveyard,
                card: Some(names::BONDED_CONSTRUCT),
                count: 2,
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
];

const FELL: &[Scenario] =
    &[
        Scenario::new("Kraven takes counters when Fell destroys an opposing creature")
            .interaction(&[names::BALDUVIAN_BEARS, names::KRAVEN_THE_HUNTER])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::KRAVEN_THE_HUNTER, names::SWAMP, names::SWAMP])
            .hand(P0, &[names::FELL])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::BALDUVIAN_BEARS])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::FELL),
                Action::choose(P0, DecisionKind::Target, names::BALDUVIAN_BEARS),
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
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::KRAVEN_THE_HUNTER,
                    token: false,
                    power: 5,
                    toughness: 4,
                }),
            ]),
    ];

const LIGHTNING_BOLT: &[Scenario] = &[
    Scenario::new("Moonshadow gets counters for permanent cards put into its controller's graveyard from anywhere")
            .interaction(&[names::MOONSHADOW, names::ONE_WITH_NOTHING, names::SILVERCOAT_LION, names::THOUGHT_SCOUR])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .permanents(P0, &[Permanent::new(names::MOONSHADOW).counters(CounterKind::MinusOne, 6), Permanent::new(names::SILVERCOAT_LION), Permanent::new(names::MOUNTAIN), Permanent::new(names::ISLAND), Permanent::new(names::SWAMP)])
        .hand(P0, &[names::LIGHTNING_BOLT, names::THOUGHT_SCOUR, names::ONE_WITH_NOTHING])
        .library(P0, &[names::GRIZZLY_BEARS, names::GRIZZLY_BEARS, names::GRIZZLY_BEARS, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
            Action::cast(P0, names::LIGHTNING_BOLT),
            Action::choose(P0, DecisionKind::Target, names::SILVERCOAT_LION),
            Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
            Action::cast(P0, names::THOUGHT_SCOUR),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
            Action::cast(P0, names::ONE_WITH_NOTHING),
            Action::AdvanceTo { turn: 1, step: TurnStep::End },
            Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(names::SILVERCOAT_LION), count: 1 }),
            Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some(names::GRIZZLY_BEARS), count: 3 }),
            Action::assert(Assertion::Counters { player: P0, card: names::MOONSHADOW, kind: CounterKind::MinusOne, count: 3 }),
        ]),
];

const MURDER: &[Scenario] =
    &[
        Scenario::new("Murderous Rider goes to the bottom of the library when it dies")
            .interaction(&[names::MURDEROUS_RIDER])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MURDEROUS_RIDER])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
            .hand(P1, &[names::MURDER])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P1, names::MURDER),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::MURDEROUS_RIDER,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::MURDEROUS_RIDER),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Library,
                    card: Some(names::MURDEROUS_RIDER),
                    count: 1,
                }),
            ]),
    ];

const BLASTFIRE_BOLT: &[Scenario] =
    &[
        Scenario::new("Omnath deals damage when Omnath and another Elemental die")
            .interaction(&[
                names::LIGHTNING_BOLT,
                names::LIGHTNING_ELEMENTAL,
                names::OMNATH_LOCUS_OF_RAGE,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[names::OMNATH_LOCUS_OF_RAGE, names::LIGHTNING_ELEMENTAL],
            )
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .hand(P1, &[names::BLASTFIRE_BOLT, names::LIGHTNING_BOLT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P1, names::LIGHTNING_BOLT),
                Action::choose(P1, DecisionKind::Target, names::LIGHTNING_ELEMENTAL),
                Action::cast(P1, names::BLASTFIRE_BOLT),
                Action::choose(P1, DecisionKind::Target, names::OMNATH_LOCUS_OF_RAGE),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::BLASTFIRE_BOLT),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::OMNATH_LOCUS_OF_RAGE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_ELEMENTAL),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];

const CHROMATIC_STAR: &[Scenario] =
    &[
        Scenario::new("Chromatic Star draws when Nature's Claim destroys it")
            .interaction(&[names::NATURES_CLAIM])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::FOREST, names::CHROMATIC_STAR])
            .hand(P0, &[names::NATURES_CLAIM])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::NATURES_CLAIM),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 24,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::NATURES_CLAIM),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::CHROMATIC_STAR),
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

const FOOTLIGHT_FIEND: &[Scenario] =
    &[
        Scenario::new("Footlight Fiend deals damage when sacrificed to Phyrexian Vault")
            .interaction(&[names::PHYREXIAN_VAULT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::FOOTLIGHT_FIEND,
                    names::PHYREXIAN_VAULT,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::PHYREXIAN_VAULT, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::FOOTLIGHT_FIEND),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::PHYREXIAN_VAULT,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::PHYREXIAN_VAULT,
                    count: 0,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::DARING_DEMOLITION, DARING_DEMOLITION),
    (names::ELENDA_THE_DUSK_ROSE, ELENDA_THE_DUSK_ROSE),
    (names::INFERNAL_SCARRING, INFERNAL_SCARRING),
    (names::BONDED_CONSTRUCT, BONDED_CONSTRUCT),
    (names::FELL, FELL),
    (names::LIGHTNING_BOLT, LIGHTNING_BOLT),
    (names::MURDER, MURDER),
    (names::BLASTFIRE_BOLT, BLASTFIRE_BOLT),
    (names::CHROMATIC_STAR, CHROMATIC_STAR),
    (names::FOOTLIGHT_FIEND, FOOTLIGHT_FIEND),
];
