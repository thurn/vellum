//! Interactions translated from `XMage`'s trigger tests: damage and life loss.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, GameFormat, P0, P1, P2, P3, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const ROUSE_THE_MOB: &[Scenario] =
    &[
        Scenario::new("Rouse the Mob with strive is copied by Zada for each other creature")
            .interaction(&[names::SILVERCOAT_LION, names::ZADA_HEDRON_GRINDER])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::ZADA_HEDRON_GRINDER,
                    names::SILVERCOAT_LION,
                ],
            )
            .hand(P0, &[names::ROUSE_THE_MOB])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::ROUSE_THE_MOB),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::choose(P0, DecisionKind::Target, names::ZADA_HEDRON_GRINDER),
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
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::ROUSE_THE_MOB),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::ZADA_HEDRON_GRINDER,
                    token: false,
                    power: 5,
                    toughness: 3,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::ZADA_HEDRON_GRINDER),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(8),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            549_755_813_888,
                            0,
                            17_179_869_184,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2048),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 3)),
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::SILVERCOAT_LION,
                    token: false,
                    power: 4,
                    toughness: 2,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::SILVERCOAT_LION),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 67_108_864, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(2048),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((4, 2)),
                    },
                }),
            ]),
    ];

const CHANDRAS_PHOENIX: &[Scenario] =
    &[
        Scenario::new("Lightning Bolt to the face returns Chandra's Phoenix")
            .interaction(&[names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MOUNTAIN])
            .hand(P0, &[names::LIGHTNING_BOLT])
            .graveyard(P0, &[names::CHANDRAS_PHOENIX])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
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
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::CHANDRAS_PHOENIX),
                    count: 1,
                }),
            ]),
    ];

const CHANDRA_NALAAR: &[Scenario] =
    &[
        Scenario::new("Chandra Nalaar's damage returns Chandra's Phoenix")
            .interaction(&[names::CHANDRAS_PHOENIX])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::CHANDRA_NALAAR])
            .graveyard(P0, &[names::CHANDRAS_PHOENIX])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::CHANDRA_NALAAR, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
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
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::CHANDRAS_PHOENIX),
                    count: 1,
                }),
            ]),
    ];

const FELIX_FIVE_BOOTS: &[Scenario] = &[
    Scenario::new("Nettle Drone's noncombat damage does not trigger Felix a second time")
        .interaction(&[names::CURIOSITY, names::NETTLE_DRONE])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[names::FELIX_FIVE_BOOTS, names::NETTLE_DRONE, names::ISLAND],
        )
        .hand(P0, &[names::CURIOSITY])
        .library(P0, &[names::ISLAND; 20])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::CURIOSITY),
            Action::choose(P0, DecisionKind::Target, names::NETTLE_DRONE),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::activate(P0, names::NETTLE_DRONE, 0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Stack { count: 1 }),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
        ]),
    Scenario::new("Felix doubles only the combat damage triggers of damage to a player")
        .interaction(&[
            names::ELITE_VANGUARD,
            names::RAGING_GOBLIN,
            names::UMEZAWAS_JITTE,
            names::WALL_OF_BLOSSOMS,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[
                names::FELIX_FIVE_BOOTS,
                names::UMEZAWAS_JITTE,
                names::SWAMP,
                names::SWAMP,
                names::ELITE_VANGUARD,
                names::RAGING_GOBLIN,
            ],
        )
        .library(P0, &[names::ISLAND; 20])
        .battlefield(P1, &[names::WALL_OF_BLOSSOMS])
        .library(P1, &[names::ISLAND; 20])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, names::UMEZAWAS_JITTE, 2),
            Action::choose(P0, DecisionKind::Target, names::ELITE_VANGUARD),
            Action::choose(P0, DecisionKind::Attacker, names::ELITE_VANGUARD),
            Action::choose(P0, DecisionKind::Attacker, names::RAGING_GOBLIN),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::choose(P1, DecisionKind::Blocker, names::WALL_OF_BLOSSOMS),
            Action::choose(P1, DecisionKind::BlockTarget, names::ELITE_VANGUARD),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::CombatDamage,
            },
            Action::assert(Assertion::Stack { count: 1 }),
            Action::pass(P0),
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::UMEZAWAS_JITTE,
                kind: CounterKind::Charge,
                count: 2,
            }),
        ]),
];

const HUNTERS_INSIGHT: &[Scenario] =
    &[
        Scenario::new("Hunter's Insight draws for the combat damage Stampeding Rhino deals")
            .interaction(&[names::STAMPEDING_RHINO])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::STAMPEDING_RHINO,
                ],
            )
            .hand(P0, &[names::HUNTERS_INSIGHT])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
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
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::STAMPEDING_RHINO),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::DeclareBlockers,
                },
                Action::cast(P0, names::HUNTERS_INSIGHT),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 5,
                }),
            ]),
    ];

const BOOK_OF_RASS: &[Scenario] =
    &[
        Scenario::new("Ob Nixilis ignores a payment of 2 life for Book of Rass")
            .interaction(&[
                names::ISAMARU_HOUND_OF_KONDA,
                names::OB_NIXILIS_CAPTIVE_KINGPIN,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(P0, &[names::OB_NIXILIS_CAPTIVE_KINGPIN])
            .library(P0, &[names::ISLAND; 20])
            .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P1, 20)
            .library(P1, &[names::ISLAND; 20])
            .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P2, 20)
            .library(P2, &[names::ISLAND; 20])
            .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P3, 20)
            .battlefield(P3, &[names::FOREST, names::FOREST, names::BOOK_OF_RASS])
            .library(P3, &[names::ISLAND; 20])
            .command_zone(P3, &[names::ISAMARU_HOUND_OF_KONDA])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P3, names::BOOK_OF_RASS, 0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];

const ACOLYTE_OF_XATHRID: &[Scenario] =
    &[
        Scenario::new("Ob Nixilis triggers when Acolyte of Xathrid makes an opponent lose 1 life")
            .interaction(&[
                names::ISAMARU_HOUND_OF_KONDA,
                names::OB_NIXILIS_CAPTIVE_KINGPIN,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    names::SWAMP,
                    names::SWAMP,
                    names::ACOLYTE_OF_XATHRID,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P1, 20)
            .library(P1, &[names::ISLAND; 20])
            .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P2, 20)
            .library(P2, &[names::ISLAND; 20])
            .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P3, 20)
            .library(P3, &[names::ISLAND; 20])
            .command_zone(P3, &[names::ISAMARU_HOUND_OF_KONDA])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::ACOLYTE_OF_XATHRID, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P2 }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];

const BLOOD_PACT: &[Scenario] = &[
    Scenario::new("Ob Nixilis ignores Blood Pact's loss of 2 life")
        .interaction(&[
            names::ISAMARU_HOUND_OF_KONDA,
            names::OB_NIXILIS_CAPTIVE_KINGPIN,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .seats(4)
        .format(GameFormat::Commander)
        .life(P0, 20)
        .battlefield(
            P0,
            &[
                names::OB_NIXILIS_CAPTIVE_KINGPIN,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::BLOOD_PACT])
        .library(P0, &[names::ISLAND; 20])
        .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
        .life(P1, 20)
        .library(P1, &[names::ISLAND; 20])
        .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
        .life(P2, 20)
        .library(P2, &[names::ISLAND; 20])
        .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
        .life(P3, 20)
        .library(P3, &[names::ISLAND; 20])
        .command_zone(P3, &[names::ISAMARU_HOUND_OF_KONDA])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, names::BLOOD_PACT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::OB_NIXILIS_CAPTIVE_KINGPIN,
                kind: CounterKind::PlusOne,
                count: 0,
            }),
        ]),
];

const OB_NIXILIS_CAPTIVE_KINGPIN: &[Scenario] =
    &[
        Scenario::new("Ob Nixilis triggers when Orzhov Guildmage makes each opponent lose 1 life")
            .interaction(&[names::ISAMARU_HOUND_OF_KONDA, names::ORZHOV_GUILDMAGE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::ORZHOV_GUILDMAGE,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P1, 20)
            .library(P1, &[names::ISLAND; 20])
            .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P2, 20)
            .library(P2, &[names::ISLAND; 20])
            .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P3, 20)
            .library(P3, &[names::ISLAND; 20])
            .command_zone(P3, &[names::ISAMARU_HOUND_OF_KONDA])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::ORZHOV_GUILDMAGE, 1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];

const CRUSHING_DISAPPOINTMENT: &[Scenario] =
    &[
        Scenario::new("Ob Nixilis ignores Crushing Disappointment's loss of 2 life")
            .interaction(&[
                names::ISAMARU_HOUND_OF_KONDA,
                names::OB_NIXILIS_CAPTIVE_KINGPIN,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .seats(4)
            .format(GameFormat::Commander)
            .life(P0, 20)
            .battlefield(
                P0,
                &[
                    names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::CRUSHING_DISAPPOINTMENT])
            .library(P0, &[names::ISLAND; 20])
            .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P1, 20)
            .library(P1, &[names::ISLAND; 20])
            .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P2, 20)
            .library(P2, &[names::ISLAND; 20])
            .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
            .life(P3, 20)
            .library(P3, &[names::ISLAND; 20])
            .command_zone(P3, &[names::ISAMARU_HOUND_OF_KONDA])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::CRUSHING_DISAPPOINTMENT),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::OB_NIXILIS_CAPTIVE_KINGPIN,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ROUSE_THE_MOB, ROUSE_THE_MOB),
    (names::CHANDRAS_PHOENIX, CHANDRAS_PHOENIX),
    (names::CHANDRA_NALAAR, CHANDRA_NALAAR),
    (names::FELIX_FIVE_BOOTS, FELIX_FIVE_BOOTS),
    (names::HUNTERS_INSIGHT, HUNTERS_INSIGHT),
    (names::BOOK_OF_RASS, BOOK_OF_RASS),
    (names::ACOLYTE_OF_XATHRID, ACOLYTE_OF_XATHRID),
    (names::BLOOD_PACT, BLOOD_PACT),
    (
        names::OB_NIXILIS_CAPTIVE_KINGPIN,
        OB_NIXILIS_CAPTIVE_KINGPIN,
    ),
    (names::CRUSHING_DISAPPOINTMENT, CRUSHING_DISAPPOINTMENT),
];
