//! Interactions translated from `XMage`'s first strike and damage assignment tests.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const DARKSTEEL_GARGOYLE: &[Scenario] = &[
    Scenario::new("a trampler divides past an indestructible blocker already dealt lethal damage")
        .interaction(&[
            names::DROGSKOL_REAVER,
            names::PRIMAL_RAGE,
            names::SERRA_ANGEL,
        ])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::DARKSTEEL_GARGOYLE, names::SERRA_ANGEL])
        .library(
            P1,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .battlefield(P1, &[names::DROGSKOL_REAVER, names::PRIMAL_RAGE])
        .actions(&[
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::pass(P1),
            Action::choose(P1, DecisionKind::Attacker, names::DROGSKOL_REAVER),
            Action::choose(P0, DecisionKind::Blocker, names::DARKSTEEL_GARGOYLE),
            Action::choose(P0, DecisionKind::Blocker, names::SERRA_ANGEL),
            Action::choose(P1, DecisionKind::DamageDivision, names::DARKSTEEL_GARGOYLE),
            Action::answer(P1, DecisionKind::DamageDivision, Pick::Done),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 20,
            }),
            Action::assert(Assertion::Controls {
                player: P0,
                card: names::SERRA_ANGEL,
                count: 1,
            }),
        ]),
    Scenario::new(
        "a trampler owes no damage to an indestructible blocker already dealt lethal damage",
    )
    .interaction(&[names::DROGSKOL_REAVER, names::PRIMAL_RAGE])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::DARKSTEEL_GARGOYLE])
    .battlefield(P1, &[names::DROGSKOL_REAVER, names::PRIMAL_RAGE])
    .library(
        P1,
        &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
    )
    .actions(&[
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::choose(P1, DecisionKind::Attacker, names::DROGSKOL_REAVER),
        Action::choose(P0, DecisionKind::Blocker, names::DARKSTEEL_GARGOYLE),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: names::DARKSTEEL_GARGOYLE,
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: names::DROGSKOL_REAVER,
            count: 1,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 17,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 26,
        }),
    ]),
];

const PHYREXIAN_UNLIFE: &[Scenario] = &[Scenario::new(
    "combat damage that takes life below 0 at once gives Phyrexian Unlife no poison",
)
.interaction(&[names::LIGHTNING_BOLT, names::SILVERCOAT_LION])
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
        names::PHYREXIAN_UNLIFE,
    ],
)
.hand(
    P0,
    &[
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
    ],
)
.battlefield(P1, &[names::SILVERCOAT_LION, names::SILVERCOAT_LION])
.actions(&[
    Action::pass(P0),
    Action::pass(P0),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::pass(P1),
    Action::choose(P1, DecisionKind::Attacker, names::SILVERCOAT_LION),
    Action::choose(P1, DecisionKind::Attacker, names::SILVERCOAT_LION),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::End,
    },
    Action::assert(Assertion::PlayerCounters {
        player: P0,
        kind: CounterKind::Poison,
        count: 0,
    }),
    Action::assert(Assertion::Controls {
        player: P1,
        card: names::SILVERCOAT_LION,
        count: 2,
    }),
    Action::assert(Assertion::Life {
        player: P0,
        life: -2,
    }),
    Action::assert(Assertion::Life {
        player: P1,
        life: 20,
    }),
])];

const BLADEBRAND: &[Scenario] =
    &[
        Scenario::new("a deathtouch trampler assigns 1 damage to its blocker")
            .interaction(&[names::COLOSSAL_DREADMAW, names::COLOSSAPEDE])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SWAMP, names::SWAMP, names::COLOSSAL_DREADMAW])
            .hand(P0, &[names::BLADEBRAND])
            .battlefield(P1, &[names::COLOSSAPEDE])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::BLADEBRAND),
                Action::choose(P0, DecisionKind::Target, names::COLOSSAL_DREADMAW),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::COLOSSAL_DREADMAW),
                Action::choose(P1, DecisionKind::Blocker, names::COLOSSAPEDE),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
            ]),
    ];

const KINDLED_FURY: &[Scenario] =
    &[
        Scenario::new("first strike given before damage lets a creature strike first")
            .interaction(&[names::WHITE_KNIGHT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::WHITE_KNIGHT])
            .battlefield(P1, &[names::GRIZZLY_BEARS, names::MOUNTAIN])
            .hand(P1, &[names::KINDLED_FURY])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Attacker, names::WHITE_KNIGHT),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Blocker, names::GRIZZLY_BEARS),
                Action::cast(P1, names::KINDLED_FURY),
                Action::choose(P1, DecisionKind::Target, names::GRIZZLY_BEARS),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::GRIZZLY_BEARS),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::WHITE_KNIGHT),
                    count: 1,
                }),
            ]),
    ];

const MARDU_RUNEMARK: &[Scenario] =
    &[
        Scenario::new("a creature that loses first strike deals no second damage")
            .interaction(&[names::CENTAUR_COURSER, names::BILE_URCHIN])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::CENTAUR_COURSER,
                    names::BILE_URCHIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[names::MARDU_RUNEMARK])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::MARDU_RUNEMARK),
                Action::choose(P0, DecisionKind::Target, names::CENTAUR_COURSER),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::CENTAUR_COURSER),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 134_217_728, 0, 0, 0, 0, 4096]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(1),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 5)),
                    },
                }),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::CENTAUR_COURSER),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::activate(P0, names::BILE_URCHIN, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::CENTAUR_COURSER),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(16),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 134_217_728, 0, 0, 0, 0, 4096]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 5)),
                    },
                }),
            ]),
    ];

const DOUBLE_CLEAVE: &[Scenario] =
    &[
        Scenario::new("a first striker given double strike after first damage deals damage again")
            .interaction(&[names::WHITE_KNIGHT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::WHITE_KNIGHT, names::MOUNTAIN, names::MOUNTAIN])
            .hand(P0, &[names::DOUBLE_CLEAVE])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::WHITE_KNIGHT),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::cast(P0, names::DOUBLE_CLEAVE),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::WHITE_KNIGHT),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            288_230_376_151_711_744,
                            32_768,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32_769),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((2, 2)),
                    },
                }),
            ]),
    ];

const SPELLEATER_WOLVERINE: &[Scenario] =
    &[
        Scenario::new("losing double strike after first strike damage stops the second damage")
            .interaction(&[
                names::HEAP_DOLL,
                names::LIGHTNING_BOLT,
                names::DIVINATION,
                names::PREY_UPON,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::SPELLEATER_WOLVERINE, names::HEAP_DOLL])
            .graveyard(
                P0,
                &[names::LIGHTNING_BOLT, names::DIVINATION, names::PREY_UPON],
            )
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::SPELLEATER_WOLVERINE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(8),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 524_288]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(32_768),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 2)),
                    },
                }),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::SPELLEATER_WOLVERINE),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::activate(P0, names::HEAP_DOLL, 0),
                Action::choose(P0, DecisionKind::Target, names::DIVINATION),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::pass(P0),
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
                        name: Some(names::SPELLEATER_WOLVERINE),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(8),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 524_288]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 2)),
                    },
                }),
            ]),
    ];

const DAZZLING_REFLECTION: &[Scenario] =
    &[
        Scenario::new("preventing first strike damage leaves no second damage")
            .interaction(&[names::WHITE_KNIGHT, names::WARPATH_GHOUL])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    names::WHITE_KNIGHT,
                    names::WARPATH_GHOUL,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[names::DAZZLING_REFLECTION])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::WHITE_KNIGHT),
                Action::choose(P0, DecisionKind::Attacker, names::WARPATH_GHOUL),
                Action::pass(P0),
                Action::cast(P0, names::DAZZLING_REFLECTION),
                Action::choose(P0, DecisionKind::Target, names::WHITE_KNIGHT),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::FirstStrikeDamage,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
    ];

const ROGRAKH_SON_OF_ROHGAHH: &[Scenario] =
    &[
        Scenario::new("a 0-power first striker that grows after first damage deals none")
            .interaction(&[names::BATTLEGROWTH])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::ROGRAKH_SON_OF_ROHGAHH, names::FOREST])
            .hand(P0, &[names::BATTLEGROWTH])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::ROGRAKH_SON_OF_ROHGAHH),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::BATTLEGROWTH),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::ROGRAKH_SON_OF_ROHGAHH,
                    token: false,
                    power: 1,
                    toughness: 2,
                }),
            ]),
    ];

const NIGHTHOWLER: &[Scenario] =
    &[
        Scenario::new("Nighthowler grows only after combat damage is dealt")
            .interaction(&[names::PAIN_SEER, names::SILVERCOAT_LION])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::PAIN_SEER])
            .graveyard(P0, &[names::SILVERCOAT_LION])
            .battlefield(P1, &[names::NIGHTHOWLER])
            .graveyard(P1, &[names::SILVERCOAT_LION])
            .actions(&[
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Attacker, names::NIGHTHOWLER),
                Action::choose(P0, DecisionKind::Blocker, names::PAIN_SEER),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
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
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::NIGHTHOWLER),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::PAIN_SEER),
                    count: 1,
                }),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::DARKSTEEL_GARGOYLE, DARKSTEEL_GARGOYLE),
    (names::PHYREXIAN_UNLIFE, PHYREXIAN_UNLIFE),
    (names::BLADEBRAND, BLADEBRAND),
    (names::KINDLED_FURY, KINDLED_FURY),
    (names::MARDU_RUNEMARK, MARDU_RUNEMARK),
    (names::DOUBLE_CLEAVE, DOUBLE_CLEAVE),
    (names::SPELLEATER_WOLVERINE, SPELLEATER_WOLVERINE),
    (names::DAZZLING_REFLECTION, DAZZLING_REFLECTION),
    (names::ROGRAKH_SON_OF_ROHGAHH, ROGRAKH_SON_OF_ROHGAHH),
    (names::NIGHTHOWLER, NIGHTHOWLER),
];
