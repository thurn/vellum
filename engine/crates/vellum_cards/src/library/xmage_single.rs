//! Interactions translated from `XMage`'s single card tests.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const DON_ANDRES: &[Scenario] = &[Scenario::new(
    "Don Andres boosts a creature taken with Act of Treason and not a creature you own",
)
.interaction(&[
    names::ACT_OF_TREASON,
    names::LLANOWAR_ELVES,
    names::ELVISH_MYSTIC,
])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::DON_ANDRES_THE_RENEGADE,
        names::LLANOWAR_ELVES,
    ],
)
.hand(P0, &[names::ACT_OF_TREASON])
.library(P0, &[names::ISLAND; 20])
.battlefield(P1, &[names::ELVISH_MYSTIC])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::ACT_OF_TREASON),
    Action::choose(P0, DecisionKind::Target, names::ELVISH_MYSTIC),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::LLANOWAR_ELVES,
        token: false,
        power: 1,
        toughness: 1,
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P0,
            name: Some(names::LLANOWAR_ELVES),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(16),
            types: vellum_card::Types(4),
            subtypes: vellum_card::Subtypes([0, 0, 0, 1_152_921_504_606_846_976, 256, 0, 0, 0, 0]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(0),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((1, 1)),
        },
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P0,
            name: Some(names::LLANOWAR_ELVES),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(16),
            types: vellum_card::Types(4),
            subtypes: vellum_card::Subtypes([0, 0, 0, 1_152_921_504_606_846_976, 256, 0, 0, 0, 0]),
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
        card: names::LLANOWAR_ELVES,
        subtype: vellum_card::Subtype::Pirate,
        has: false,
    }),
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::ELVISH_MYSTIC,
        token: false,
        power: 3,
        toughness: 3,
    }),
    Action::assert(Assertion::PermanentState {
        object: SnapshotRef {
            zone: Zone::Battlefield,
            player: P0,
            name: Some(names::ELVISH_MYSTIC),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(16),
            types: vellum_card::Types(4),
            subtypes: vellum_card::Subtypes([
                0,
                0,
                0,
                1_152_921_504_606_846_976,
                256,
                0,
                134_217_728,
                0,
                0,
            ]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(12_582_916),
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
            name: Some(names::ELVISH_MYSTIC),
            index: 0,
        },
        state: vellum_scenario_types::PermanentState {
            colors: vellum_card::Colors(16),
            types: vellum_card::Types(4),
            subtypes: vellum_card::Subtypes([
                0,
                0,
                0,
                1_152_921_504_606_846_976,
                256,
                0,
                134_217_728,
                0,
                0,
            ]),
            all_creature_types: false,
            keywords: vellum_card::Keywords(12_582_916),
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((3, 3)),
        },
    }),
    Action::assert(Assertion::Subtype {
        player: P0,
        card: names::ELVISH_MYSTIC,
        subtype: vellum_card::Subtype::Pirate,
        has: true,
    }),
])];

const TAKKLEMAGGOT: &[Scenario] =
    &[
        Scenario::new("Takklemaggot moves on to another creature and stays when none can take it")
            .interaction(&[names::HARVEST_HAND, "Mist Leopard", names::WHITE_KNIGHT])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
            )
            .hand(P0, &[names::TAKKLEMAGGOT])
            .library(P0, &[names::ISLAND; 20])
            .battlefield(
                P1,
                &[names::HARVEST_HAND, names::WHITE_KNIGHT, "Mist Leopard"],
            )
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::TAKKLEMAGGOT),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::HARVEST_HAND,
                    token: false,
                    power: 2,
                    toughness: 2,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::HARVEST_HAND,
                    token: false,
                    power: 2,
                    toughness: 1,
                }),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: names::HARVEST_HAND,
                    token: false,
                    power: 2,
                    toughness: 1,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 4,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Scrounged Scythe",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::TAKKLEMAGGOT,
                    count: 1,
                }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 5,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Mist Leopard",
                    token: false,
                    power: 3,
                    toughness: 2,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 6,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Mist Leopard",
                    token: false,
                    power: 3,
                    toughness: 1,
                }),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 7,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Mist Leopard",
                    token: false,
                    power: 3,
                    toughness: 1,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 8,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Mist Leopard"),
                    count: 1,
                }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 9,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 10,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 11,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 12,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
            ]),
    ];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::DON_ANDRES_THE_RENEGADE, DON_ANDRES),
    (names::TAKKLEMAGGOT, TAKKLEMAGGOT),
];
