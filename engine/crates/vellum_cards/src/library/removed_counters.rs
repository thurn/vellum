//! Removing a counter of any kind from one target that is a permanent or a player
//! ([CR 122.1]): "A counter is a marker placed on an object or player".
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::prelude::Action;
use vellum_scenario::{Counters, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SLITH: &str = names::ETCHED_SLITH;
const PLUS: CounterKind = CounterKind::PlusOne;
const ENERGY: CounterKind = CounterKind::Energy;

/// The Slith attacks and nothing blocks it. Its first trigger puts a +1/+1 counter on it, and the
/// scenario's next answer is about the second.
const HIT: [Action; 3] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(SLITH),
];

/// Etched Slith's "When you do, you may remove a counter from another target permanent or
/// opponent".
pub const REMOVED: &[Scenario] = &[
    Scenario::new("Etched Slith removes a counter from an opponent's creature")
        .battlefield(P0, &[SLITH])
        .permanents(
            P1,
            &[Permanent::new(props::VANILLA.card)
                .counters(PLUS, 2)
                .tapped()],
        )
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            // Not the Slith itself: the creature and the opponent.
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.removes_counter(PLUS),
            ME.counters(SLITH, PLUS, 1),
            THEM.counters(props::VANILLA.card, PLUS, 1),
            THEM.life(19),
        ]),
    Scenario::new("Etched Slith removes one of an opponent's counters of the chosen kind")
        .battlefield(P0, &[SLITH])
        .player_counters(
            P1,
            &[
                Counters {
                    kind: ENERGY,
                    count: 3,
                },
                Counters {
                    kind: CounterKind::Experience,
                    count: 2,
                },
            ],
        )
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            ME.deciding(DecisionKind::Mode, 3),
            ME.removes_counter(ENERGY),
            THEM.player_counters(ENERGY, 2),
            THEM.player_counters(CounterKind::Experience, 2),
        ]),
    Scenario::new("Etched Slith may leave the counters where they are")
        .battlefield(P0, &[SLITH])
        .player_counters(
            P1,
            &[Counters {
                kind: CounterKind::Poison,
                count: 3,
            }],
        )
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            ME.stops_removing(),
            THEM.player_counters(CounterKind::Poison, 3),
        ]),
    // Ruling: "the reflexive ability will trigger once for each +1/+1 counter you put on it this
    // way."
    Scenario::new("Etched Slith's second ability triggers once for each counter put")
        .interaction(&[names::DOUBLING_SEASON])
        .battlefield(P0, &[SLITH, names::DOUBLING_SEASON])
        .player_counters(
            P1,
            &[Counters {
                kind: ENERGY,
                count: 3,
            }],
        )
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            Resolve,
            ME.removes_counter(ENERGY),
            Resolve,
            ME.removes_counter(ENERGY),
            ME.counters(SLITH, PLUS, 2),
            THEM.player_counters(ENERGY, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SLITH, REMOVED)];
