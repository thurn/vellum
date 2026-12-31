//! Interactions translated from XMage's tests of continuous effects.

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
