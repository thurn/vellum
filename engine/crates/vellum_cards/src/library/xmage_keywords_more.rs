//! Interactions translated from `XMage`'s keyword ability tests, second part.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const HYPNOTIC_GRIFTER: &[Scenario] = &[
    Scenario::new("Hypnotic Grifter connives away a nonland card and gets a counter")
        .interaction(&[names::LEDGER_SHREDDER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::HYPNOTIC_GRIFTER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::LEDGER_SHREDDER])
        .actions(&[
            Action::activate(P0, names::HYPNOTIC_GRIFTER, 0),
            Action::choose(P0, DecisionKind::ChooseObject, names::LEDGER_SHREDDER),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::HYPNOTIC_GRIFTER,
                token: false,
                power: 2,
                toughness: 3,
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
                card: Some(names::LEDGER_SHREDDER),
                count: 1,
            }),
        ]),
    Scenario::new("A card discarded by connive can be cast for its madness cost")
        .interaction(&[names::ALMS_OF_THE_VEIN])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::HYPNOTIC_GRIFTER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[names::ALMS_OF_THE_VEIN])
        .actions(&[
            Action::activate(P0, names::HYPNOTIC_GRIFTER, 0),
            Action::choose(P0, DecisionKind::ChooseObject, names::ALMS_OF_THE_VEIN),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::HYPNOTIC_GRIFTER,
                token: false,
                power: 2,
                toughness: 3,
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
                card: Some(names::ALMS_OF_THE_VEIN),
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 23,
            }),
            Action::assert(Assertion::Life {
                player: P1,
                life: 17,
            }),
        ]),
];

const BURN_TRAIL: &[Scenario] =
    &[
        Scenario::new("Burn Trail cast without conspire taps no creature")
            .interaction(&[names::GOBLIN_ROUGHRIDER, names::RAGING_GOBLIN])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::GOBLIN_ROUGHRIDER,
                    names::RAGING_GOBLIN,
                ],
            )
            .hand(P0, &[names::BURN_TRAIL])
            .actions(&[
                Action::cast(P0, names::BURN_TRAIL),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::BURN_TRAIL),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::GOBLIN_ROUGHRIDER,
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::RAGING_GOBLIN,
                    count: 0,
                }),
            ]),
    ];

const DAXOSS_TORMENT: &[Scenario] = &[
    Scenario::new("Daxos's Torment with constellation survives a penalty to its toughness")
        .interaction(&[names::NIGHT_OF_SOULS_BETRAYAL])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::NIGHT_OF_SOULS_BETRAYAL,
            ],
        )
        .hand(P0, &[names::DAXOSS_TORMENT])
        .actions(&[
            Action::cast(P0, names::DAXOSS_TORMENT),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::DAXOSS_TORMENT),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::DAXOSS_TORMENT,
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DAXOSS_TORMENT,
                token: false,
                power: 4,
                toughness: 4,
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::DAXOSS_TORMENT,
                creature: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::DAXOSS_TORMENT,
                subtype: vellum_card::Subtype::Demon,
                has: true,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DAXOSS_TORMENT),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(4),
                    types: vellum_card::Types(12),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(260),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((4, 4)),
                },
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DAXOSS_TORMENT),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(4),
                    types: vellum_card::Types(12),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(260),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((4, 4)),
                },
            }),
        ]),
    Scenario::new("Invert the Skies takes flying from a constellation flyer and leaves its haste")
        .interaction(&[names::INVERT_THE_SKIES])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        .hand(P0, &[names::DAXOSS_TORMENT])
        .battlefield(
            P1,
            &[names::FOREST, names::FOREST, names::FOREST, names::FOREST],
        )
        .hand(P1, &[names::INVERT_THE_SKIES])
        .actions(&[
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 1,
            }),
            Action::cast(P0, names::DAXOSS_TORMENT),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::pass(P1),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::pass(P1),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: None,
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::DAXOSS_TORMENT,
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DAXOSS_TORMENT,
                token: false,
                power: 5,
                toughness: 5,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DAXOSS_TORMENT),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(4),
                    types: vellum_card::Types(12),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(260),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((5, 5)),
                },
            }),
            Action::pass(P0),
            Action::cast(P1, names::INVERT_THE_SKIES),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DAXOSS_TORMENT,
                token: false,
                power: 5,
                toughness: 5,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DAXOSS_TORMENT),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(4),
                    types: vellum_card::Types(12),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(4),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((5, 5)),
                },
            }),
        ]),
    Scenario::new("A later constellation trigger gives Daxos's Torment flying over Gravity Sphere")
        .interaction(&[names::GRAVITY_SPHERE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::DAXOSS_TORMENT, names::GRAVITY_SPHERE])
        .actions(&[
            Action::cast(P0, names::DAXOSS_TORMENT),
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::cast(P0, names::GRAVITY_SPHERE),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::DAXOSS_TORMENT),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::DAXOSS_TORMENT,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Hand,
                card: Some(names::GRAVITY_SPHERE),
                count: 0,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::GRAVITY_SPHERE,
                count: 1,
            }),
            Action::assert(Assertion::Pt {
                player: P0,
                card: names::DAXOSS_TORMENT,
                token: false,
                power: 5,
                toughness: 5,
            }),
            Action::assert(Assertion::Creature {
                player: P0,
                card: names::DAXOSS_TORMENT,
                creature: true,
            }),
            Action::assert(Assertion::Subtype {
                player: P0,
                card: names::DAXOSS_TORMENT,
                subtype: vellum_card::Subtype::Demon,
                has: true,
            }),
            Action::assert(Assertion::PermanentState {
                object: SnapshotRef {
                    zone: Zone::Battlefield,
                    player: P0,
                    name: Some(names::DAXOSS_TORMENT),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(4),
                    types: vellum_card::Types(12),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(260),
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
                    name: Some(names::DAXOSS_TORMENT),
                    index: 0,
                },
                state: vellum_scenario_types::PermanentState {
                    colors: vellum_card::Colors(4),
                    types: vellum_card::Types(12),
                    subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                    all_creature_types: false,
                    keywords: vellum_card::Keywords(260),
                    damage: 0,
                    attached_to: None,
                    enchanted_player: None,
                    pt: Some((5, 5)),
                },
            }),
        ]),
    Scenario::new(
        "Daxos's Torment made red by Chaoslace becomes a creature again at the next enchantment",
    )
    .interaction(&[names::ARCHETYPE_OF_COURAGE, names::CHAOSLACE])
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::MOUNTAIN,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .hand(
        P0,
        &[
            names::DAXOSS_TORMENT,
            names::CHAOSLACE,
            names::ARCHETYPE_OF_COURAGE,
        ],
    )
    .library(
        P0,
        &[
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island",
        ],
    )
    .library(
        P1,
        &[
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
            "Island", "Island", "Island", "Island",
        ],
    )
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, names::DAXOSS_TORMENT),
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
        Action::assert(Assertion::Controls {
            player: P0,
            card: names::DAXOSS_TORMENT,
            count: 1,
        }),
        Action::assert(Assertion::Colors {
            player: P0,
            zone: Zone::Battlefield,
            card: names::DAXOSS_TORMENT,
            colors: vellum_card::Colors(4),
        }),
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
        Action::cast(P0, names::CHAOSLACE),
        Action::choose(P0, DecisionKind::Target, names::DAXOSS_TORMENT),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Pt {
            player: P0,
            card: names::DAXOSS_TORMENT,
            token: false,
            power: 0,
            toughness: 0,
        }),
        Action::assert(Assertion::Colors {
            player: P0,
            zone: Zone::Battlefield,
            card: names::DAXOSS_TORMENT,
            colors: vellum_card::Colors(8),
        }),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 5,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, names::ARCHETYPE_OF_COURAGE),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 5,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Pt {
            player: P0,
            card: names::DAXOSS_TORMENT,
            token: false,
            power: 5,
            toughness: 5,
        }),
        Action::assert(Assertion::PermanentState {
            object: SnapshotRef {
                zone: Zone::Battlefield,
                player: P0,
                name: Some(names::DAXOSS_TORMENT),
                index: 0,
            },
            state: vellum_scenario_types::PermanentState {
                colors: vellum_card::Colors(8),
                types: vellum_card::Types(12),
                subtypes: vellum_card::Subtypes([0, 0, 0, 70_368_744_177_664, 0, 0, 0, 0, 0]),
                all_creature_types: false,
                keywords: vellum_card::Keywords(261),
                damage: 0,
                attached_to: None,
                enchanted_player: None,
                pt: Some((5, 5)),
            },
        }),
        Action::assert(Assertion::Colors {
            player: P0,
            zone: Zone::Battlefield,
            card: names::DAXOSS_TORMENT,
            colors: vellum_card::Colors(8),
        }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 5,
            step: TurnStep::End,
        },
    ]),
];

const AKROAN_JAILER: &[Scenario] = &[Scenario::new(
    "Radiant Flames with one color of mana kills only the one-toughness creatures",
)
.interaction(&[names::RADIANT_FLAMES, names::SILVERCOAT_LION])
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::SILVERCOAT_LION,
        names::AKROAN_JAILER,
    ],
)
.hand(P0, &[names::RADIANT_FLAMES])
.battlefield(P1, &[names::SILVERCOAT_LION, names::AKROAN_JAILER])
.actions(&[
    Action::cast(P0, names::RADIANT_FLAMES),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::AKROAN_JAILER),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::SILVERCOAT_LION,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::AKROAN_JAILER),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::SILVERCOAT_LION,
        count: 1,
    }),
])];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::HYPNOTIC_GRIFTER, HYPNOTIC_GRIFTER),
    (names::BURN_TRAIL, BURN_TRAIL),
    (names::DAXOSS_TORMENT, DAXOSS_TORMENT),
    (names::AKROAN_JAILER, AKROAN_JAILER),
];
