//! Mana abilities that put counters on their source ([CR 605.1a], [CR 302.6]) and
//! battlefield-wide `BlocksOnly` restrictions ([CR 509.1b], [CR 702.25]).
//!
//! [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
//! [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 702.25]: https://yawgatog.com/resources/magic-rules/#R70225

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const WALL: &str = names::WALL_OF_ROOTS;
const SIDAR: &str = names::SIDAR_KONDO_OF_JAMURAA;
const BEAR: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const REACH: &str = names::ARBOREAL_GRAZER;
const GIANT: &str = names::HILL_GIANT;
const GROWTH: &str = names::GIANT_GROWTH;
const FREE: &str = props::COLORLESS_CREATURE.card;
const MINUS_0_1: CounterKind = CounterKind::MinusZeroMinusOne;

/// Wall of Roots's "Put a -0/-1 counter on this creature: Add {G}. Activate only once each turn."
pub const PUT_COUNTER_MANA: &[Scenario] = &[
    Scenario::new(
        "Wall of Roots makes green mana once on each player's turn with summoning sickness",
    )
    .interaction(&[GROWTH])
    .permanents(P0, &[Permanent::new(WALL).sick(), Permanent::new(BEAR)])
    .hand(P0, &[GROWTH, GROWTH, FREE])
    .library(P0, &[names::FOREST])
    .library(P1, &[names::FOREST])
    .actions(&[
        ME.casts(GROWTH),
        ME.targets(BEAR),
        Resolve,
        ME.counters(WALL, MINUS_0_1, 1),
        ME.pt(WALL, 0, 4),
        ME.tapped(WALL, 0),
        ME.pt(BEAR, 5, 5),
        // Once each turn: only Pass and the free creature remain, not Wall of Roots or Growth.
        ME.deciding(DecisionKind::Priority, 2),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.passes(),
        ME.casts(GROWTH),
        ME.targets(BEAR),
        ME.counters(WALL, MINUS_0_1, 2),
        ME.pt(WALL, 0, 3),
        ME.pt(BEAR, 5, 5),
    ]),
    Scenario::new("Wall of Roots pays its fifth -0/-1 counter before state-based actions")
        .interaction(&[GROWTH])
        .permanents(
            P0,
            &[
                Permanent::new(WALL).counters(MINUS_0_1, 4),
                Permanent::new(BEAR),
            ],
        )
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEAR),
            ME.has(Zone::Graveyard, WALL, 1),
            Resolve,
            ME.pt(BEAR, 5, 5),
        ]),
    Scenario::new("Solemnity prevents activating Wall of Roots")
        .interaction(&[GROWTH, names::SOLEMNITY])
        .battlefield(P0, &[WALL, names::SOLEMNITY, BEAR])
        .hand(P0, &[GROWTH, FREE])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// Sidar Kondo of Jamuraa's "Creatures your opponents control without flying or reach can't block
/// creatures with power 2 or less."
pub const BLOCKS_ONLY_OPPONENTS: &[Scenario] = &[
    Scenario::new(
        "Sidar Kondo excludes opponents' ground blockers at power 2 while flyers and reach can block",
    )
    .interaction(&[REACH])
    .battlefield(P0, &[SIDAR])
    .battlefield(P1, &[BEAR, FLIER, REACH])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(SIDAR),
        // Only the flyer, the reach creature and done: the ground Bear cannot block.
        THEM.deciding(DecisionKind::Blocker, 3),
        THEM.chooses(DecisionKind::Blocker, REACH),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(1, TurnStep::DeclareBlockers),
        stack(1),
        Resolve,
        THEM.pt(REACH, -1, 2),
    ]),
    Scenario::new("Sidar Kondo allows opponents' ground creatures to block power 3 attackers")
        .interaction(&[GIANT])
        .battlefield(P0, &[SIDAR, GIANT])
        .battlefield(P1, &[BEAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEAR),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.attacking(GIANT, 1),
        ]),
    Scenario::new("Sidar Kondo does not restrict its controller's own ground blockers")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SIDAR, BEAR])
        .battlefield(P1, &[BEAR])
        .actions(&[
            THEM.attacks_with(BEAR),
            ME.chooses(DecisionKind::Blocker, BEAR),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::DeclareBlockers),
            THEM.attacking(BEAR, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(WALL, PUT_COUNTER_MANA), (SIDAR, BLOCKS_ONLY_OPPONENTS)];
