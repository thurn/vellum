//! Interactions translated from `XMage`'s single card tests, sets ACR to C18, third part.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const CAVERN_OF_SOULS: &[Scenario] = &[
    Scenario::new("a creature spell of the chosen type cast with Cavern of Souls resolves")
        .interaction(&[names::AZURE_DRAKE])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::CAVERN_OF_SOULS, names::AZURE_DRAKE])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::PlayLand {
                player: P0,
                card: names::CAVERN_OF_SOULS,
            },
            Action::answer(
                P0,
                DecisionKind::ChooseObject,
                Pick::Named { name: "Drake" },
            ),
            Action::cast(P0, names::AZURE_DRAKE),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::AZURE_DRAKE,
                count: 1,
            }),
        ]),
    Scenario::new(
        "a creature returned by Unsummon can be countered when recast without Cavern of Souls mana",
    )
    .interaction(&[names::UNSUMMON])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
    .hand(
        P0,
        &[names::FOREST, names::CAVERN_OF_SOULS, names::RUNECLAW_BEAR],
    )
    .library(P0, &[names::ISLAND; 20])
    .battlefield(
        P1,
        &[
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .hand(
        P1,
        &[names::COUNTERSPELL, names::COUNTERSPELL, names::UNSUMMON],
    )
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::PlayLand {
            player: P0,
            card: names::CAVERN_OF_SOULS,
        },
        Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Bear" }),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, names::RUNECLAW_BEAR),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::cast(P1, names::COUNTERSPELL),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: names::RUNECLAW_BEAR,
            count: 1,
        }),
        Action::pass(P0),
        Action::pass(P1),
        Action::cast(P1, names::UNSUMMON),
        Action::pass(P1),
        Action::PlayLand {
            player: P0,
            card: names::FOREST,
        },
        Action::cast(P0, names::RUNECLAW_BEAR),
        Action::cast(P1, names::COUNTERSPELL),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: names::CAVERN_OF_SOULS,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(names::RUNECLAW_BEAR),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(names::COUNTERSPELL),
            count: 2,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(names::UNSUMMON),
            count: 1,
        }),
    ]),
];

const AZURE_DRAKE: &[Scenario] =
    &[
        Scenario::new("a Remove Soul counters an Azure Drake cast without Cavern of Souls mana")
            .interaction(&[names::REMOVE_SOUL])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
            .hand(P0, &[names::ISLAND, names::AZURE_DRAKE])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::ISLAND, names::ISLAND])
            .hand(P1, &[names::REMOVE_SOUL])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::PlayLand {
                    player: P0,
                    card: names::ISLAND,
                },
                Action::cast(P0, names::AZURE_DRAKE),
                Action::cast(P1, names::REMOVE_SOUL),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::AZURE_DRAKE,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::AZURE_DRAKE),
                    count: 1,
                }),
            ]),
    ];

const CHAMPION_OF_LAMBHOLT: &[Scenario] =
    &[
        Scenario::new("Champion of Lambholt grows for each token from Increasing Devotion")
            .interaction(&[names::INCREASING_DEVOTION])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::CHAMPION_OF_LAMBHOLT,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[names::INCREASING_DEVOTION])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::INCREASING_DEVOTION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::CHAMPION_OF_LAMBHOLT,
                    token: false,
                    power: 6,
                    toughness: 6,
                }),
            ]),
    ];

const EXQUISITE_BLOOD: &[Scenario] =
    &[
        Scenario::new("Exquisite Blood gains life for each way an opponent loses it")
            .interaction(&[
                names::BUMP_IN_THE_NIGHT,
                names::LIGHTNING_BOLT,
                names::RAGING_GOBLIN,
                names::SHOCK,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::SWAMP,
                    names::EXQUISITE_BLOOD,
                    names::RAGING_GOBLIN,
                    names::RAGING_GOBLIN,
                ],
            )
            .hand(P0, &[names::LIGHTNING_BOLT, names::BUMP_IN_THE_NIGHT])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[names::SHOCK])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P0, names::BUMP_IN_THE_NIGHT),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Attacker, names::RAGING_GOBLIN),
                Action::choose(P0, DecisionKind::Attacker, names::RAGING_GOBLIN),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, names::SHOCK),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 12,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 26,
                }),
            ]),
    ];

const GISELA_BLADE_OF_GOLDNIGHT: &[Scenario] =
    &[
        Scenario::new("Gisela doubles a Banefire aimed at an opponent")
            .interaction(&[names::BANEFIRE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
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
                    names::GISELA_BLADE_OF_GOLDNIGHT,
                ],
            )
            .hand(P1, &[names::BANEFIRE])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P1, names::BANEFIRE),
                Action::answer(P1, DecisionKind::X, Pick::Number { n: 5 }),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 10,
                }),
            ]),
    ];

const OUTWIT: &[Scenario] =
    &[
        Scenario::new("Outwit counters a Lightning Bolt that targets a player")
            .interaction(&[names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::MOUNTAIN])
            .hand(P0, &[names::LIGHTNING_BOLT])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::ISLAND])
            .hand(P1, &[names::OUTWIT])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::assert(Assertion::CastAvailable {
                    player: P1,
                    zone: Zone::Hand,
                    card: names::OUTWIT,
                    available: true,
                }),
                Action::cast(P1, names::OUTWIT),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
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
                    card: Some(names::OUTWIT),
                    count: 1,
                }),
            ]),
    ];

const SENTINEL_TOWER: &[Scenario] =
    &[
        Scenario::new("Sentinel Tower deals more damage for each instant cast that turn")
            .interaction(&[names::REACH_THROUGH_MISTS])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SENTINEL_TOWER,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(
                P0,
                &[
                    names::REACH_THROUGH_MISTS,
                    names::REACH_THROUGH_MISTS,
                    names::REACH_THROUGH_MISTS,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::MEMNITE, names::BALDUVIAN_BEARS])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::REACH_THROUGH_MISTS),
                Action::choose(P0, DecisionKind::Target, names::MEMNITE),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::REACH_THROUGH_MISTS),
                Action::choose(P0, DecisionKind::Target, names::BALDUVIAN_BEARS),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::MEMNITE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::BALDUVIAN_BEARS),
                    count: 1,
                }),
            ]),
    ];

const AUGMENTING_AUTOMATON: &[Scenario] =
    &[
        Scenario::new("a Shock that targets a planeswalker leaves the creatures alone")
            .interaction(&[
                names::KIORA_THE_CRASHING_WAVE,
                names::RAZORCLAW_BEAR,
                names::SHOCK,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::MOUNTAIN])
            .hand(P0, &[names::SHOCK])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[
                    names::AUGMENTING_AUTOMATON,
                    names::BALDUVIAN_BEARS,
                    names::RAZORCLAW_BEAR,
                    names::KIORA_THE_CRASHING_WAVE,
                ],
            )
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::SHOCK),
                Action::choose(P0, DecisionKind::Target, names::KIORA_THE_CRASHING_WAVE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SHOCK,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::AUGMENTING_AUTOMATON,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::BALDUVIAN_BEARS,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::RAZORCLAW_BEAR,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::KIORA_THE_CRASHING_WAVE,
                    count: 0,
                }),
            ]),
    ];

const EMERIA_SHEPHERD: &[Scenario] = &[Scenario::new(
    "Emeria Shepherd returns Bruna straight to the battlefield when a Plains enters",
)
.interaction(&[names::BRUNA_THE_FADING_LIGHT])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::EMERIA_SHEPHERD,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
    ],
)
.hand(P0, &[names::PLAINS])
.graveyard(P0, &[names::BRUNA_THE_FADING_LIGHT])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::PlayLand {
        player: P0,
        card: names::PLAINS,
    },
    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: Some(names::PLAINS),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::BRUNA_THE_FADING_LIGHT),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: Some(names::BRUNA_THE_FADING_LIGHT),
        count: 0,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::BRUNA_THE_FADING_LIGHT,
        count: 1,
    }),
])];

const HALIMAR_TIDECALLER: &[Scenario] =
    &[
        Scenario::new("Halimar Tidecaller gives an animated Treetop Village flying")
            .interaction(&[names::TREETOP_VILLAGE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::HALIMAR_TIDECALLER,
                    names::TREETOP_VILLAGE,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::activate(P0, names::TREETOP_VILLAGE, 2),
                Action::choose(P0, DecisionKind::Attacker, names::TREETOP_VILLAGE),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::TREETOP_VILLAGE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(36),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            17_592_186_044_416,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2304),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::TREETOP_VILLAGE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(36),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            17_592_186_044_416,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2304),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
            ]),
    ];

const KALASTRIA_HEALER: &[Scenario] =
    &[
        Scenario::new("an Ally token from Captain's Claws triggers Kalastria Healer")
            .interaction(&[names::CAPTAINS_CLAWS])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::KALASTRIA_HEALER,
                    names::CAPTAINS_CLAWS,
                    names::PLAINS,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::activate(P0, names::CAPTAINS_CLAWS, 2),
                Action::choose(P0, DecisionKind::Attacker, names::KALASTRIA_HEALER),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 21,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
            ]),
    ];

const ALANIA_DIVERGENT_STORM: &[Scenario] = &[
    Scenario::new("Alania copies the first Otter spell of a turn when Coruscation Mage is cast")
        .interaction(&[names::CORUSCATION_MAGE])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND])
    .hand(P0, &[names::CORUSCATION_MAGE, names::ALANIA_DIVERGENT_STORM])
    .library(P0, &[names::ISLAND; 20])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::cast(P0, names::ALANIA_DIVERGENT_STORM),
        Action::cast(P0, names::CORUSCATION_MAGE),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: names::CORUSCATION_MAGE, count: 2 }),
        Action::assert(Assertion::Controls { player: P0, card: names::ALANIA_DIVERGENT_STORM, count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Hand, card: None, count: 1 }),
    ]),
    Scenario::new("Alania does not copy an artifact or enchantment spell such as Arcane Signet or Ajani's Welcome")
        .interaction(&[names::AJANIS_WELCOME, names::ARCANE_SIGNET])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS, names::ALANIA_DIVERGENT_STORM])
    .hand(P0, &[names::MEMNITE, names::ARCANE_SIGNET, names::AJANIS_WELCOME])
    .library(P0, &[names::ISLAND; 20])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::cast(P0, names::MEMNITE),
        Action::cast(P0, names::ARCANE_SIGNET),
        Action::cast(P0, names::AJANIS_WELCOME),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: names::MEMNITE, count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: names::ARCANE_SIGNET, count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: names::AJANIS_WELCOME, count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Hand, card: None, count: 0 }),
    ]),
];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::CAVERN_OF_SOULS, CAVERN_OF_SOULS),
    (names::AZURE_DRAKE, AZURE_DRAKE),
    (names::CHAMPION_OF_LAMBHOLT, CHAMPION_OF_LAMBHOLT),
    (names::EXQUISITE_BLOOD, EXQUISITE_BLOOD),
    (names::GISELA_BLADE_OF_GOLDNIGHT, GISELA_BLADE_OF_GOLDNIGHT),
    (names::OUTWIT, OUTWIT),
    (names::SENTINEL_TOWER, SENTINEL_TOWER),
    (names::AUGMENTING_AUTOMATON, AUGMENTING_AUTOMATON),
    (names::EMERIA_SHEPHERD, EMERIA_SHEPHERD),
    (names::HALIMAR_TIDECALLER, HALIMAR_TIDECALLER),
    (names::KALASTRIA_HEALER, KALASTRIA_HEALER),
    (names::ALANIA_DIVERGENT_STORM, ALANIA_DIVERGENT_STORM),
];
