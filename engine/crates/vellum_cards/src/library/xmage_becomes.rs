//! Interactions translated from `XMage`'s continuous effect tests, first part.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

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
                    subtypes: vellum_card::Subtypes([0, 0, 0, 34_359_738_368, 0, 0, 0, 0, 0]),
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
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 281_474_976_710_656, 0]),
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

const YAWGMOTHS_WILL: &[Scenario] =
    &[
        Scenario::new("Yawgmoth's Will casts Reviving Dose and a creature from the graveyard")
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
                        subtypes: vellum_card::Subtypes([33_554_432, 0, 0, 0, 0, 0, 0, 2, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32_768),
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
                        subtypes: vellum_card::Subtypes([33_554_432, 0, 0, 0, 0, 0, 0, 2, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32_768),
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
                    subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 140_737_488_355_328, 0, 0]),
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
        Scenario::new("after Shock kills a creature, Pizza Face makes Mind Stone a 3/3 Mutant")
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
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            0,
                            4_503_599_627_370_496,
                            0,
                            0,
                            0,
                        ]),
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

const TRIBAL_UNITY: &[Scenario] =
    &[
        Scenario::new("Tribal Unity naming Elf boosts Bloom Tender and not a Goblin")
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

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::LIFECRAFT_AWAKENING, LIFECRAFT_AWAKENING),
    (names::YAWGMOTHS_WILL, YAWGMOTHS_WILL),
    (names::SERPENTINE_AMBUSH, SERPENTINE_AMBUSH),
    (names::GIDEON_BLACKBLADE, GIDEON_BLACKBLADE),
    (names::DOES_MACHINES, DOES_MACHINES),
    (names::PIZZA_FACE_GASTROMANCER, PIZZA_FACE_GASTROMANCER),
    (names::TRIBAL_UNITY, TRIBAL_UNITY),
    (names::AERIAL_MODIFICATION, AERIAL_MODIFICATION),
];
