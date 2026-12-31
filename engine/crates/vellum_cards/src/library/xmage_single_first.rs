//! Interactions translated from `XMage`'s single card tests, sets ACR to C18, first part.

use crate::names;
use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, P3, Pick, Scenario};
use vellum_scenario_types::GameFormat;
use vellum_scenario_types::SnapshotRef;

const ADRESTIA: &[Scenario] = &[Scenario::new(
    "Adrestia attacks as a Vehicle that is also an Assassin when Nekrataal crews it",
)
.interaction(&[names::NEKRATAAL])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(P0, &[names::ADRESTIA, names::NEKRATAAL])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::pass(P0),
    Action::pass(P0),
    Action::activate(P0, names::ADRESTIA, 1),
    Action::choose(P0, DecisionKind::Attacker, names::ADRESTIA),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Subtype {
        player: P0,
        card: names::ADRESTIA,
        subtype: vellum_card::Subtype::Vehicle,
        has: true,
    }),
    Action::assert(Assertion::Creature {
        player: P0,
        card: names::ADRESTIA,
        creature: true,
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P0,
            name: Some(names::ADRESTIA),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(0),
            types: vellum_card::Types(5),
            subtypes: vellum_card::Subtypes([
                2_199_023_255_552,
                0,
                1_125_899_906_842_624,
                0,
                0,
                0,
                0,
                0,
                0,
            ]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(131_072),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((4, 3)),
        },
    }),
    Action::assert(Assertion::Subtype {
        player: P0,
        card: names::ADRESTIA,
        subtype: vellum_card::Subtype::Assassin,
        has: true,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: None,
        count: 1,
    }),
])];

const APPLE_OF_EDEN_ISU_RELIC: &[Scenario] = &[Scenario::new(
    "Apple of Eden lets its controller cast a Lightning Bolt exiled from an opponent's hand",
)
.interaction(&[names::LIGHTNING_BOLT])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(P0, &[names::APPLE_OF_EDEN_ISU_RELIC, names::SWAMP])
.library(P0, &[names::ISLAND; 20])
.hand(
    P1,
    &[names::LIGHTNING_BOLT, names::FOREST, names::GRIZZLY_BEARS],
)
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::activate(P0, names::APPLE_OF_EDEN_ISU_RELIC, 0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PrecombatMain,
    },
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: None,
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Exile,
        card: Some(names::LIGHTNING_BOLT),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Exile,
        card: Some(names::LIGHTNING_BOLT),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Exile,
        card: Some(names::FOREST),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Exile,
        card: Some(names::FOREST),
        count: 1,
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
        count: 1,
    }),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: None,
        count: 1,
    }),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::PlayLand {
        player: P0,
        card: names::FOREST,
    },
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::PostcombatMain,
    },
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: None,
        count: 2,
    }),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 2,
        step: TurnStep::Upkeep,
    },
    Action::assert(Assertion::Life {
        player: P0,
        life: 16,
    }),
    Action::assert(Assertion::Life {
        player: P1,
        life: 17,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::APPLE_OF_EDEN_ISU_RELIC),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::LIGHTNING_BOLT),
        count: 1,
    }),
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::FOREST,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: Some(names::GRIZZLY_BEARS),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: Some(names::LIGHTNING_BOLT),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: Some(names::FOREST),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: None,
        count: 3,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Exile,
        card: None,
        count: 0,
    }),
])];

const SHAY_CORMAC: &[Scenario] =
    &[
        Scenario::new("Fell destroys a creature whose ward Shay Cormac took away")
            .interaction(&[names::FELL, names::TOMAKUL_HONOR_GUARD])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[names::SHAY_CORMAC, names::SWAMP, names::SWAMP, names::SWAMP],
            )
            .hand(P0, &[names::FELL])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::TOMAKUL_HONOR_GUARD])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, names::SHAY_CORMAC, 0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::cast(P0, names::FELL),
                Action::choose(P0, DecisionKind::Target, names::TOMAKUL_HONOR_GUARD),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::TOMAKUL_HONOR_GUARD,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(names::TOMAKUL_HONOR_GUARD),
                    count: 1,
                }),
            ]),
    ];

const AJANIS_AID: &[Scenario] =
    &[
        Scenario::new("Ajani's Aid prevents none of a Prodigal Pyromancer's noncombat damage")
            .interaction(&[names::PRODIGAL_PYROMANCER])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::AJANIS_AID])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::PRODIGAL_PYROMANCER])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::activate(P0, names::AJANIS_AID, 1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::activate(P1, names::PRODIGAL_PYROMANCER, 0),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::AJANIS_AID),
                    count: 1,
                }),
            ]),
    ];

const GONTIS_MACHINATIONS: &[Scenario] =
    &[
        Scenario::new("three Lightning Bolts trigger Gonti's Machinations only once")
            .interaction(&[names::LIGHTNING_BOLT])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
            .hand(
                P0,
                &[
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                    names::LIGHTNING_BOLT,
                ],
            )
            .library(P0, &[names::ISLAND; 20])
            .battlefield(P1, &[names::GONTIS_MACHINATIONS])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, names::LIGHTNING_BOLT),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::MOUNTAIN,
                    count: 3,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: names::MOUNTAIN,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(names::LIGHTNING_BOLT),
                    count: 3,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 11,
                }),
                Action::assert(Assertion::PlayerCounters {
                    player: P1,
                    kind: CounterKind::Energy,
                    count: 1,
                }),
            ]),
    ];

const HOPE_OF_GHIRAPUR: &[Scenario] = &[
    Scenario::new("Hope of Ghirapur stops the damaged player from casting a Shock until its controller's next turn")
        .interaction(&[names::SHOCK])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::HOPE_OF_GHIRAPUR])
    .library(P0, &[names::ISLAND; 20])
    .battlefield(P1, &[names::MOUNTAIN])
    .hand(P1, &[names::SHOCK])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P1),
        Action::choose(P0, DecisionKind::Attacker, names::HOPE_OF_GHIRAPUR),
        Action::pass(P1),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P1),
        Action::activate(P0, names::HOPE_OF_GHIRAPUR, 0),
        Action::pass(P1),
        Action::AdvanceTo { turn: 2, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::ActivationAvailable { player: P1, card: names::SHOCK, available: false }),
        Action::pass(P1),
        Action::AdvanceTo { turn: 2, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Life { player: P0, life: 20 }),
        Action::assert(Assertion::Life { player: P1, life: 19 }),
        Action::assert(Assertion::Controls { player: P0, card: names::HOPE_OF_GHIRAPUR, count: 0 }),
    ]),
];

const SHARE_THE_SPOILS: &[Scenario] = &[
    Scenario::new("Share the Spoils exiles from the remaining libraries when a Banehound attack makes a player lose")
        .interaction(&[names::BANEHOUND])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .seats(4)
    .format(GameFormat::Commander)
    .life(P0, 20)
    .battlefield(P0, &[names::SHARE_THE_SPOILS, names::BANEHOUND])
    .library(P0, &[names::ISLAND; 20])
    .command_zone(P0, &[names::ISAMARU_HOUND_OF_KONDA])
    .life(P1, 1)
    .library(P1, &[names::ISLAND; 20])
    .command_zone(P1, &[names::ISAMARU_HOUND_OF_KONDA])
    .life(P2, 20)
    .library(P2, &[names::ISLAND; 20])
    .command_zone(P2, &[names::ISAMARU_HOUND_OF_KONDA])
    .life(P3, 20)
    .library(P3, &[names::ISLAND; 20])
    .command_zone(P3, &[names::ISAMARU_HOUND_OF_KONDA])
    .actions(&[
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, names::BANEHOUND),
        Action::answer(P0, DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: None, count: 1 }),
        Action::assert(Assertion::Count { player: P3, zone: Zone::Exile, card: None, count: 1 }),
        Action::assert(Assertion::Count { player: P2, zone: Zone::Exile, card: None, count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: None, count: 0 }),
    ]),
    Scenario::new("Share the Spoils lets a player cast Tana from among the exiled cards")
        .interaction(&[names::EXOTIC_ORCHARD, names::RELIQUARY_TOWER, names::TANA_THE_BLOODSOWER])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .seats(4)
    .format(GameFormat::Commander)
    .life(P0, 20)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
    .hand(P0, &[names::SHARE_THE_SPOILS])
    .library(P0, &[names::EXOTIC_ORCHARD, names::TANA_THE_BLOODSOWER, names::RELIQUARY_TOWER, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND])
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
Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, names::SHARE_THE_SPOILS),
        Action::cast(P0, names::TANA_THE_BLOODSOWER),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Controls { player: P0, card: names::TANA_THE_BLOODSOWER, count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some(names::TANA_THE_BLOODSOWER), count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some(names::RELIQUARY_TOWER), count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: None, count: 1 }),
        Action::assert(Assertion::Count { player: P3, zone: Zone::Exile, card: None, count: 1 }),
        Action::assert(Assertion::Count { player: P2, zone: Zone::Exile, card: None, count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: None, count: 1 }),
    ]),
];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ADRESTIA, ADRESTIA),
    (names::APPLE_OF_EDEN_ISU_RELIC, APPLE_OF_EDEN_ISU_RELIC),
    (names::SHAY_CORMAC, SHAY_CORMAC),
    (names::AJANIS_AID, AJANIS_AID),
    (names::GONTIS_MACHINATIONS, GONTIS_MACHINATIONS),
    (names::HOPE_OF_GHIRAPUR, HOPE_OF_GHIRAPUR),
    (names::SHARE_THE_SPOILS, SHARE_THE_SPOILS),
];
