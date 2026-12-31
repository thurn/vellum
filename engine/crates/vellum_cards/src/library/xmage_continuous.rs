//! Interactions translated from XMage's continuous effect tests, second part.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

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
        Action::assert(Assertion::ActivationAvailable {
            player: P1,
            card: names::NANTUKO_HUSK,
            available: false,
        }),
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
            Action::assert(Assertion::ActivationAvailable {
                player: P1,
                card: names::CHILDREN_OF_KORLIS,
                available: false,
            }),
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

const QUESTING_BEAST: &[Scenario] = &[
    Scenario::new("Questing Beast lets Balduvian Bears' combat damage get through Bubble Matrix")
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

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SPARKSHAPER_VISIONARY, SPARKSHAPER_VISIONARY),
    (names::ANGEL_OF_JUBILATION, ANGEL_OF_JUBILATION),
    (names::QUESTING_BEAST, QUESTING_BEAST),
    (names::TURN_TO_FROG, TURN_TO_FROG),
    (names::LIZARD_CONNORSS_CURSE, LIZARD_CONNORSS_CURSE),
    (names::COAT_OF_ARMS, COAT_OF_ARMS),
    (names::OPALESCENCE, OPALESCENCE),
];
