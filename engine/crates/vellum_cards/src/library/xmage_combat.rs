//! Interactions translated from `XMage`'s continuous effect tests, third part.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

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
                        subtypes: vellum_card::Subtypes([
                            33_554_432, 0, 0, 0, 0, 0, 0, 0, 8_388_608,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32_768),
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
                        subtypes: vellum_card::Subtypes([
                            33_554_432, 0, 0, 0, 0, 0, 0, 0, 8_388_608,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32_768),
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

const SAGE_OF_THE_MAZE: &[Scenario] =
    &[
        Scenario::new("Sage of the Maze animates a Forest at twice its controller's Gates")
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
                        subtypes: vellum_card::Subtypes([8, 0, 0, 2_147_483_648, 0, 0, 0, 0, 0]),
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
                        subtypes: vellum_card::Subtypes([8, 0, 0, 2_147_483_648, 0, 0, 0, 0, 0]),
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

const MIND_TRANSFER_PROTOCOL: &[Scenario] =
    &[
        Scenario::new("Mind Transfer Protocol makes Boon Satyr a 4/5 that is still a Satyr")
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
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            72_057_594_037_927_936,
                            0,
                            0,
                        ]),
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
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            72_057_594_037_927_936,
                            0,
                            0,
                        ]),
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
            ]),
    ];

const IMPRISONED_IN_THE_MOON: &[Scenario] = &[Scenario::new(
    "an imprisoned Urza's Mine keeps its land types, so the Urza lands still pay for Wurmcoil",
)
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
])];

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

const VERDELOTH_THE_ANCIENT: &[Scenario] =
    &[
        Scenario::new("Verdeloth boosts other Treefolk but not itself")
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

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ENSOUL_ARTIFACT, ENSOUL_ARTIFACT),
    (names::GOBLIN_GOLIATH, GOBLIN_GOLIATH),
    (names::SCALE_UP, SCALE_UP),
    (names::SAGE_OF_THE_MAZE, SAGE_OF_THE_MAZE),
    (names::MIND_TRANSFER_PROTOCOL, MIND_TRANSFER_PROTOCOL),
    (names::IMPRISONED_IN_THE_MOON, IMPRISONED_IN_THE_MOON),
    (names::ALMS_BEAST, ALMS_BEAST),
    (names::VERDELOTH_THE_ANCIENT, VERDELOTH_THE_ANCIENT),
];
