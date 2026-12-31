//! Interactions translated from XMage's tests of effects that change what a permanent is.

use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};

use crate::names;
use vellum_scenario_types::SnapshotRef;

const AERIAL_MODIFICATION: &[Scenario] =
    &[
        Scenario::new("Aerial Modification makes an uncrewed Goliath Truck a creature")
            .interaction(&[names::GOLIATH_TRUCK])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::GOLIATH_TRUCK,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[names::AERIAL_MODIFICATION])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::GOLIATH_TRUCK,
                    creature: false,
                }),
                Action::cast(P0, names::AERIAL_MODIFICATION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::GOLIATH_TRUCK,
                    creature: true,
                }),
            ]),
    ];

const LIZARD_CONNORSS_CURSE: &[Scenario] = &[Scenario::new(
    "Connors's Curse turns a flying artifact creature into a Lizard without flying",
)
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[names::FOREST, names::FOREST, names::FOREST, names::FOREST],
)
.hand(P0, &[names::LIZARD_CONNORSS_CURSE])
.battlefield(P1, &[names::ORNITHOPTER])
.actions(&[
    Action::cast(P0, names::LIZARD_CONNORSS_CURSE),
    Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Pt {
        player: P1,
        card: names::ORNITHOPTER,
        token: false,
        power: 4,
        toughness: 4,
    }),
    Action::assert(Assertion::Colors {
        player: P1,
        zone: Zone::Battlefield,
        card: names::ORNITHOPTER,
        colors: vellum_card::Colors(16),
    }),
    Action::assert(Assertion::Creature {
        player: P1,
        card: names::ORNITHOPTER,
        creature: true,
    }),
    Action::assert(Assertion::Subtype {
        player: P1,
        card: names::ORNITHOPTER,
        subtype: vellum_card::Subtype::Lizard,
        has: true,
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P1,
            name: Some(names::ORNITHOPTER),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(16),
            types: vellum_card::Types(4),
            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 536870912, 0, 0, 0]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(0),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((4, 4)),
        },
    }),
    Action::assert(Assertion::Subtype {
        player: P1,
        card: names::ORNITHOPTER,
        subtype: vellum_card::Subtype::Thopter,
        has: false,
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P1,
            name: Some(names::ORNITHOPTER),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(16),
            types: vellum_card::Types(4),
            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 536870912, 0, 0, 0]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(0),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((4, 4)),
        },
    }),
])];

const TURN_TO_FROG: &[Scenario] = &[Scenario::new(
    "Turn to Frog on a reconfigurable Equipment creature leaves it a Frog Equipment",
)
.interaction(&[names::LIZARD_BLADES])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(P0, &[names::ISLAND, names::ISLAND, names::LIZARD_BLADES])
.hand(P0, &[names::TURN_TO_FROG])
.actions(&[
    Action::cast(P0, names::TURN_TO_FROG),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P0,
            name: Some(names::LIZARD_BLADES),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(2),
            types: vellum_card::Types(5),
            subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 2097152, 0, 0, 0, 0]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(0),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((1, 1)),
        },
    }),
    Action::assert(Assertion::Subtype {
        player: P0,
        card: names::LIZARD_BLADES,
        subtype: vellum_card::Subtype::Equipment,
        has: true,
    }),
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::LIZARD_BLADES,
        token: false,
        power: 1,
        toughness: 1,
    }),
    Action::assert(Assertion::Colors {
        player: P0,
        zone: Zone::Battlefield,
        card: names::LIZARD_BLADES,
        colors: vellum_card::Colors(2),
    }),
    Action::assert(Assertion::Subtype {
        player: P0,
        card: names::LIZARD_BLADES,
        subtype: vellum_card::Subtype::Frog,
        has: true,
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P0,
            name: Some(names::LIZARD_BLADES),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(2),
            types: vellum_card::Types(5),
            subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 2097152, 0, 0, 0, 0]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(0),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((1, 1)),
        },
    }),
    Action::assert(Assertion::Colors {
        player: P0,
        zone: Zone::Battlefield,
        card: names::LIZARD_BLADES,
        colors: vellum_card::Colors(2),
    }),
    Action::assert(Assertion::Subtype {
        player: P0,
        card: names::LIZARD_BLADES,
        subtype: vellum_card::Subtype::Lizard,
        has: false,
    }),
])];

const LIFECRAFT_AWAKENING: &[Scenario] = &[
    Scenario::new("Lifecraft Awakening animates Mind Stone with its counters")
        .interaction(&[names::MIND_STONE])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MIND_STONE,
            ],
        )
        .hand(P0, &[names::LIFECRAFT_AWAKENING])
        .actions(&[
            Action::cast(P0, names::LIFECRAFT_AWAKENING),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 2 }),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::MIND_STONE),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(0),
                    types: vellum_card::Types(5),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 34359738368, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(0),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((2, 2)),
                },
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::MIND_STONE,
                kind: CounterKind::PlusOne,
                count: 2,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::MIND_STONE,
                token: false,
                power: 2,
                toughness: 2,
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::MIND_STONE,
                creature: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::MIND_STONE,
                subtype: vellum_card::Subtype::Construct,
                has: true,
            }),
        ]),
    Scenario::new("Lifecraft Awakening on Ornithopter only adds counters to it")
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::ORNITHOPTER,
            ],
        )
        .hand(P0, &[names::LIFECRAFT_AWAKENING])
        .actions(&[
            Action::cast(P0, names::LIFECRAFT_AWAKENING),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 2 }),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::ORNITHOPTER),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(0),
                    types: vellum_card::Types(5),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 281474976710656, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(256),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((2, 4)),
                },
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::ORNITHOPTER,
                creature: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::ORNITHOPTER,
                subtype: vellum_card::Subtype::Thopter,
                has: true,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::ORNITHOPTER,
                kind: CounterKind::PlusOne,
                count: 2,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::ORNITHOPTER,
                token: false,
                power: 2,
                toughness: 4,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::ORNITHOPTER,
                subtype: vellum_card::Subtype::Construct,
                has: false,
            }),
        ]),
];

const MIND_TRANSFER_PROTOCOL: &[Scenario] =
    &[Scenario::new("Mind Transfer Protocol on Boon Satyr")
        .interaction(&[names::BOON_SATYR])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::BOON_SATYR,
            ],
        )
        .hand(P0, &[names::MIND_TRANSFER_PROTOCOL])
        .actions(&[
            Action::cast(P0, names::MIND_TRANSFER_PROTOCOL),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::BOON_SATYR),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(16),
                    types: vellum_card::Types(13),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 72057594037927936, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(2),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((4, 5)),
                },
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::BOON_SATYR,
                creature: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::BOON_SATYR,
                subtype: vellum_card::Subtype::Satyr,
                has: true,
            }),
            Action::assert(Assertion::Colors {
                player: P0,
                zone: Zone::Battlefield,
                card: names::BOON_SATYR,
                colors: vellum_card::Colors(16),
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::BOON_SATYR),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(16),
                    types: vellum_card::Types(13),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 72057594037927936, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(2),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((4, 5)),
                },
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::BOON_SATYR,
                token: false,
                power: 4,
                toughness: 5,
            }),
        ])];

const DOES_MACHINES: &[Scenario] =
    &[
        Scenario::new(
            "Does Machines turns Mind Stone into a Robot creature that stays an artifact",
        )
        .interaction(&[names::MIND_STONE])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::DOES_MACHINES,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MIND_STONE,
            ],
        )
        .actions(&[
            Action::activate(P0, names::DOES_MACHINES, 1),
            Action::pass(P0),
            Action::pass(P0),
            Action::activate(P0, names::DOES_MACHINES, 3),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::MIND_STONE),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(0),
                    types: vellum_card::Types(5),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 140737488355328, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(0),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((3, 3)),
                },
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: names::MIND_STONE,
                kind: CounterKind::PlusOne,
                count: 3,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::MIND_STONE,
                token: false,
                power: 3,
                toughness: 3,
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::MIND_STONE,
                creature: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::MIND_STONE,
                subtype: vellum_card::Subtype::Robot,
                has: true,
            }),
        ]),
    ];

const PIZZA_FACE_GASTROMANCER: &[Scenario] =
    &[
        Scenario::new("Pizza Face makes an artifact a creature that Shock can then target")
            .interaction(&[names::MIND_STONE, names::SHOCK])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::PIZZA_FACE_GASTROMANCER,
                    names::MOUNTAIN,
                    names::GRIZZLY_BEARS,
                    names::MIND_STONE,
                ],
            )
            .hand(P0, &[names::SHOCK])
            .actions(&[
                Action::cast(P0, names::SHOCK),
                Action::choose(P0, DecisionKind::Target, names::GRIZZLY_BEARS),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::MIND_STONE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 4503599627370496, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::MIND_STONE,
                    kind: CounterKind::PlusOne,
                    count: 3,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::MIND_STONE,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::MIND_STONE,
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::MIND_STONE,
                    subtype: vellum_card::Subtype::Mutant,
                    has: true,
                }),
            ]),
    ];

const SAGE_OF_THE_MAZE: &[Scenario] =
    &[
        Scenario::new("Sage of the Maze animates a Gate that stays a land")
            .interaction(&[names::AZORIUS_GUILDGATE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SAGE_OF_THE_MAZE,
                    names::AZORIUS_GUILDGATE,
                    names::FOREST,
                ],
            )
            .actions(&[
                Action::activate(P0, names::SAGE_OF_THE_MAZE, 1),
                Action::choose(P0, DecisionKind::Target, names::FOREST),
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
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::FOREST),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(36),
                        subtypes: vellum_card::Subtypes([8, 0, 0, 2147483648, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(4),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((2, 2)),
                    },
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::FOREST,
                    subtype: vellum_card::Subtype::Forest,
                    has: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::FOREST,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::FOREST,
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::FOREST,
                    subtype: vellum_card::Subtype::Citizen,
                    has: true,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::FOREST),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(36),
                        subtypes: vellum_card::Subtypes([8, 0, 0, 2147483648, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(4),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((2, 2)),
                    },
                }),
            ]),
    ];

const SCALE_UP: &[Scenario] =
    &[
        Scenario::new("Scale Up makes a reconfigurable Equipment creature a green Wurm")
            .interaction(&[names::LIZARD_BLADES])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::FOREST, names::LIZARD_BLADES])
            .hand(P0, &[names::SCALE_UP])
            .actions(&[
                Action::cast(P0, names::SCALE_UP),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::LIZARD_BLADES),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 0, 0, 0, 0, 8388608]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32768),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((6, 4)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::LIZARD_BLADES),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 0, 0, 0, 0, 8388608]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32768),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((6, 4)),
                    },
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    subtype: vellum_card::Subtype::Equipment,
                    has: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    token: false,
                    power: 6,
                    toughness: 4,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: names::LIZARD_BLADES,
                    colors: vellum_card::Colors(16),
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    subtype: vellum_card::Subtype::Wurm,
                    has: true,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: names::LIZARD_BLADES,
                    colors: vellum_card::Colors(16),
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    subtype: vellum_card::Subtype::Lizard,
                    has: false,
                }),
            ]),
    ];

const SERPENTINE_AMBUSH: &[Scenario] =
    &[
        Scenario::new("Serpentine Ambush makes a reconfigurable Equipment creature a blue Serpent")
            .interaction(&[names::LIZARD_BLADES])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::LIZARD_BLADES])
            .hand(P0, &[names::SERPENTINE_AMBUSH])
            .actions(&[
                Action::cast(P0, names::SERPENTINE_AMBUSH),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::LIZARD_BLADES),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(2),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 0, 0, 0, 2, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32768),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 5)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::LIZARD_BLADES),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(2),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([33554432, 0, 0, 0, 0, 0, 0, 2, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32768),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 5)),
                    },
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    subtype: vellum_card::Subtype::Equipment,
                    has: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    token: false,
                    power: 5,
                    toughness: 5,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: names::LIZARD_BLADES,
                    colors: vellum_card::Colors(2),
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    subtype: vellum_card::Subtype::Serpent,
                    has: true,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: names::LIZARD_BLADES,
                    colors: vellum_card::Colors(2),
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::LIZARD_BLADES,
                    subtype: vellum_card::Subtype::Lizard,
                    has: false,
                }),
            ]),
    ];

const SPARKSHAPER_VISIONARY: &[Scenario] =
    &[
        Scenario::new("Sparkshaper Visionary turns Ajani Goldmane into a flying Bird")
            .interaction(&[names::AJANI_GOLDMANE])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::SPARKSHAPER_VISIONARY, names::AJANI_GOLDMANE])
            .actions(&[
                Action::pass(P0),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::activate(P0, names::AJANI_GOLDMANE, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: names::AJANI_GOLDMANE,
                    kind: CounterKind::Loyalty,
                    count: 5,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::AJANI_GOLDMANE,
                    creature: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::AJANI_GOLDMANE,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: names::AJANI_GOLDMANE,
                    colors: vellum_card::Colors(2),
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::AJANI_GOLDMANE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(2),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 256, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(320),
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
                        name: Some(names::AJANI_GOLDMANE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(2),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 256, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(320),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::AJANI_GOLDMANE,
                    subtype: vellum_card::Subtype::Bird,
                    has: true,
                }),
                Action::assert(Assertion::Colors {
                    player: P0,
                    zone: Zone::Battlefield,
                    card: names::AJANI_GOLDMANE,
                    colors: vellum_card::Colors(2),
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::AJANI_GOLDMANE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(2),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 256, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(320),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::AJANI_GOLDMANE,
                    subtype: vellum_card::Subtype::Ajani,
                    has: false,
                }),
            ]),
    ];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::AERIAL_MODIFICATION, AERIAL_MODIFICATION),
    (names::LIZARD_CONNORSS_CURSE, LIZARD_CONNORSS_CURSE),
    (names::TURN_TO_FROG, TURN_TO_FROG),
    (names::LIFECRAFT_AWAKENING, LIFECRAFT_AWAKENING),
    (names::MIND_TRANSFER_PROTOCOL, MIND_TRANSFER_PROTOCOL),
    (names::DOES_MACHINES, DOES_MACHINES),
    (names::PIZZA_FACE_GASTROMANCER, PIZZA_FACE_GASTROMANCER),
    (names::SAGE_OF_THE_MAZE, SAGE_OF_THE_MAZE),
    (names::SCALE_UP, SCALE_UP),
    (names::SERPENTINE_AMBUSH, SERPENTINE_AMBUSH),
    (names::SPARKSHAPER_VISIONARY, SPARKSHAPER_VISIONARY),
];
