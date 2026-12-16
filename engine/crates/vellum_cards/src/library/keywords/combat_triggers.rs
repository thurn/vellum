//! Triggered combat keywords: ingest ([CR 702.115](https://yawgatog.com/resources/magic-rules/#R702115)),
//! dethrone ([CR 702.105](https://yawgatog.com/resources/magic-rules/#R702105)) and melee
//! ([CR 702.121](https://yawgatog.com/resources/magic-rules/#R702121)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// A 2/2 Eldrazi Drone with devoid and ingest.
pub const DRONE: &str = names::CULLING_DRONE;
/// A 1/1 Goblin Rogue with first strike and dethrone.
pub const CUTTHROAT: &str = names::GRENZOS_CUTTHROAT;
/// A 2/1 Human Warrior with menace and melee.
pub const PROTESTER: &str = names::DEPUTIZED_PROTESTER;

/// Unblocked, Culling Drone deals combat damage to the opponent and exiles the top card of
/// their library.
pub const INGEST_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Culling Drone deals combat damage and the opponent exiles their top card")
            .battlefield(P0, &[DRONE])
            .library(P1, &[names::PLAINS, names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(DRONE),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                THEM.has(Zone::Exile, names::PLAINS, 1),
                THEM.life(18),
            ]),
    ];

/// Grenzo's Cutthroat gets a +1/+1 counter when attacking a player tied for the most life,
/// and nothing when attacking a player with strictly less life.
pub const DETHRONE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Grenzo's Cutthroat attacks a player tied for most life and gets a counter")
        .battlefield(P0, &[CUTTHROAT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CUTTHROAT),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.counters(CUTTHROAT, CounterKind::PlusOne, 1),
            ME.pt(CUTTHROAT, 2, 2),
        ]),
    Scenario::new("Grenzo's Cutthroat attacks a player with less life and gets no counter")
        .life(P0, 20)
        .life(P1, 15)
        .battlefield(P0, &[CUTTHROAT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CUTTHROAT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.counters(CUTTHROAT, CounterKind::PlusOne, 0),
            ME.pt(CUTTHROAT, 1, 1),
            THEM.life(14),
        ]),
];

/// Deputized Protester gets +1/+1 when attacking a player, and nothing when attacking only
/// a planeswalker.
pub const MELEE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Deputized Protester attacks the player and gets +1/+1")
        .battlefield(P0, &[PROTESTER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PROTESTER),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.pt(PROTESTER, 3, 2),
        ]),
    Scenario::new("Deputized Protester attacks only a planeswalker and gets nothing")
        .battlefield(P0, &[PROTESTER])
        .battlefield(P1, &[props::PLANESWALKER.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PROTESTER),
            ME.chooses(DecisionKind::AttackTarget, props::PLANESWALKER.card),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.pt(PROTESTER, 2, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DRONE, INGEST_SCENARIOS),
    (CUTTHROAT, DETHRONE_SCENARIOS),
    (PROTESTER, MELEE_SCENARIOS),
];
