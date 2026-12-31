//! Interactions translated from `XMage`'s keyword ability tests, third part.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const SPEEDWAY_FANATIC: &[Scenario] =
    &[
        Scenario::new("A crewed vehicle that is bounced and recast is not a creature")
            .interaction(&[names::EVACUATION, names::SMUGGLERS_COPTER])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SMUGGLERS_COPTER,
                    names::SPEEDWAY_FANATIC,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .hand(P0, &[names::EVACUATION])
            .actions(&[
                Action::activate(P0, names::SMUGGLERS_COPTER, 2),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::EVACUATION),
                Action::cast(P0, names::SMUGGLERS_COPTER),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::SMUGGLERS_COPTER,
                    creature: false,
                }),
            ]),
    ];

const GIANT_OX: &[Scenario] = &[Scenario::new("Giant Ox crews with its toughness")
    .interaction(&[names::COLOSSAL_PLOW])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::GIANT_OX, names::COLOSSAL_PLOW])
    .actions(&[
        Action::activate(P0, names::COLOSSAL_PLOW, 1),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PostcombatMain,
        },
        Action::assert(Assertion::Tapped {
            player: P0,
            card: names::GIANT_OX,
            count: 1,
        }),
        Action::assert(Assertion::Creature {
            player: P0,
            card: names::COLOSSAL_PLOW,
            creature: true,
        }),
    ])];

const IRONTREAD_CRUSHER: &[Scenario] =
    &[
        Scenario::new("Kotori gives a vehicle crew 2 and it can be crewed that way")
            .interaction(&[names::KOTORI_PILOT_PRODIGY])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::KOTORI_PILOT_PRODIGY, names::IRONTREAD_CRUSHER])
            .actions(&[
                Action::activate_granted(P0, names::IRONTREAD_CRUSHER, 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::KOTORI_PILOT_PRODIGY,
                    count: 1,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::IRONTREAD_CRUSHER),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            2_199_023_255_552,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(5120),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((6, 6)),
                    },
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::IRONTREAD_CRUSHER,
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::IRONTREAD_CRUSHER,
                    subtype: vellum_card::Subtype::Vehicle,
                    has: true,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::IRONTREAD_CRUSHER),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            2_199_023_255_552,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(5120),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((6, 6)),
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::IRONTREAD_CRUSHER),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            2_199_023_255_552,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(5120),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((6, 6)),
                    },
                }),
            ]),
    ];

const HOTSHOT_MECHANIC: &[Scenario] =
    &[
        Scenario::new("Hotshot Mechanic crews as though its power were 2 greater")
            .interaction(&[names::ARADARA_EXPRESS])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::HOTSHOT_MECHANIC, names::ARADARA_EXPRESS])
            .actions(&[
                Action::activate(P0, names::ARADARA_EXPRESS, 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::HOTSHOT_MECHANIC,
                    count: 1,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::ARADARA_EXPRESS),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            2_199_023_255_552,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(4_194_304),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((8, 6)),
                    },
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: names::ARADARA_EXPRESS,
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: names::ARADARA_EXPRESS,
                    subtype: vellum_card::Subtype::Vehicle,
                    has: true,
                }),
            ]),
    ];

const DECREE_OF_PAIN: &[Scenario] = &[Scenario::new("Cycling can't be activated from a graveyard")
    .interaction(&[names::DISCIPLE_OF_GRACE])
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .graveyard(P0, &[names::DECREE_OF_PAIN])
    .battlefield(P1, &[names::DISCIPLE_OF_GRACE])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::ActivationAvailable {
            player: P0,
            card: names::DECREE_OF_PAIN,
            available: false,
        }),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: None,
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: None,
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(names::DECREE_OF_PAIN),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: names::DISCIPLE_OF_GRACE,
            count: 1,
        }),
    ])];

const DARKWATCH_ELVES: &[Scenario] =
    &[
        Scenario::new("Shadow of the Grave returns a card that was cycled this turn")
            .interaction(&[names::SHADOW_OF_THE_GRAVE])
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
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::DARKWATCH_ELVES, names::SHADOW_OF_THE_GRAVE])
            .actions(&[
                Action::activate(P0, names::DARKWATCH_ELVES, 0),
                Action::cast(P0, names::SHADOW_OF_THE_GRAVE),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::DARKWATCH_ELVES),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::DARKWATCH_ELVES),
                    count: 1,
                }),
            ]),
    ];

const ARCHANGEL_OF_THUNE: &[Scenario] =
    &[
        Scenario::new("A deathtouch attacker kills the Archangel of Thune that blocks it")
            .interaction(&[names::TYPHOID_RATS])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::ARCHANGEL_OF_THUNE])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &[names::TYPHOID_RATS])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, names::TYPHOID_RATS),
                Action::choose(P0, DecisionKind::Blocker, names::ARCHANGEL_OF_THUNE),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::ARCHANGEL_OF_THUNE),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::TYPHOID_RATS),
                    count: 1,
                }),
            ]),
    ];

const MARATH_WILL_OF_THE_WILD: &[Scenario] =
    &[
        Scenario::new("Marath's damage with Basilisk Collar kills Elesh Norn and gains life")
            .interaction(&[names::BASILISK_COLLAR, names::ELESH_NORN_GRAND_CENOBITE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::FOREST,
                    names::PLAINS,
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
                    names::BASILISK_COLLAR,
                ],
            )
            .hand(P0, &[names::MARATH_WILL_OF_THE_WILD])
            .battlefield(P1, &[names::ELESH_NORN_GRAND_CENOBITE])
            .actions(&[
                Action::cast(P0, names::MARATH_WILL_OF_THE_WILD),
                Action::activate(P0, names::BASILISK_COLLAR, 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, names::MARATH_WILL_OF_THE_WILD, 1),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 1 }),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 1 }),
                Action::choose(P0, DecisionKind::Target, names::ELESH_NORN_GRAND_CENOBITE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::MARATH_WILL_OF_THE_WILD,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::ELESH_NORN_GRAND_CENOBITE,
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 21,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
    ];

const GISA_GLORIOUS_RESURRECTOR: &[Scenario] =
    &[
        Scenario::new("A creature returned with decayed is sacrificed after it attacks")
            .interaction(&[names::DOOM_BLADE])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[names::GISA_GLORIOUS_RESURRECTOR, names::SWAMP, names::SWAMP],
            )
            .hand(P0, &[names::DOOM_BLADE])
            .library(
                P0,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .battlefield(P1, &[names::GRIZZLY_BEARS])
            .library(
                P1,
                &[
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                    "Island", "Island", "Island", "Island",
                ],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::DOOM_BLADE),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::GRIZZLY_BEARS),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::GRIZZLY_BEARS),
                    count: 1,
                }),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 5,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::GISA_GLORIOUS_RESURRECTOR,
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::GRIZZLY_BEARS,
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::GRIZZLY_BEARS,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(names::GRIZZLY_BEARS),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::GRIZZLY_BEARS),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::GRIZZLY_BEARS),
                    count: 1,
                }),
            ]),
    ];

const TRANQUIL_THICKET: &[Scenario] =
    &[
        Scenario::new("Cycling under Rest in Peace exiles the card and still draws")
            .interaction(&[names::REST_IN_PEACE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::FOREST])
            .hand(P0, &[names::TRANQUIL_THICKET])
            .battlefield(P1, &[names::REST_IN_PEACE])
            .actions(&[
                Action::activate(P0, names::TRANQUIL_THICKET, 2),
                Action::pass(P0),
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
                    zone: Zone::Exile,
                    card: Some(names::TRANQUIL_THICKET),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(names::TRANQUIL_THICKET),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: Some(names::TRANQUIL_THICKET),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
            ]),
    ];

const ORVAR_THE_ALL_FORM: &[Scenario] = &[Scenario::new(
    "Discarding Orvar to an opponent's spell copies a permanent under Rest in Peace",
)
.interaction(&[
    names::BALDUVIAN_BEARS,
    names::MIND_SLUDGE,
    names::REST_IN_PEACE,
])
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[
        names::REST_IN_PEACE,
        names::SWAMP,
        names::WASTES,
        names::WASTES,
        names::WASTES,
        names::WASTES,
        names::BALDUVIAN_BEARS,
    ],
)
.hand(P0, &[names::MIND_SLUDGE])
.hand(P1, &[names::ORVAR_THE_ALL_FORM])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::cast(P0, names::MIND_SLUDGE),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::pass(P0),
    Action::choose(P1, DecisionKind::Target, names::BALDUVIAN_BEARS),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::BALDUVIAN_BEARS,
        count: 1,
    }),
])];

const LILIANAS_CARESS: &[Scenario] =
    &[
        Scenario::new("Liliana's Caress makes a player lose 2 life for a discarded card")
            .interaction(&[names::COERCION])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .hand(P0, &[names::LILIANAS_CARESS, names::COERCION])
            .hand(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                Action::cast(P0, names::LILIANAS_CARESS),
                Action::cast(P0, names::COERCION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::LILIANAS_CARESS,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::COERCION),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::ISLAND),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(names::ISLAND),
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
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SPEEDWAY_FANATIC, SPEEDWAY_FANATIC),
    (names::GIANT_OX, GIANT_OX),
    (names::IRONTREAD_CRUSHER, IRONTREAD_CRUSHER),
    (names::HOTSHOT_MECHANIC, HOTSHOT_MECHANIC),
    (names::DECREE_OF_PAIN, DECREE_OF_PAIN),
    (names::DARKWATCH_ELVES, DARKWATCH_ELVES),
    (names::ARCHANGEL_OF_THUNE, ARCHANGEL_OF_THUNE),
    (names::MARATH_WILL_OF_THE_WILD, MARATH_WILL_OF_THE_WILD),
    (names::GISA_GLORIOUS_RESURRECTOR, GISA_GLORIOUS_RESURRECTOR),
    (names::TRANQUIL_THICKET, TRANQUIL_THICKET),
    (names::ORVAR_THE_ALL_FORM, ORVAR_THE_ALL_FORM),
    (names::LILIANAS_CARESS, LILIANAS_CARESS),
];
