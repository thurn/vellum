//! Rules-library scenarios for a replicate cost paid with the caster's counters,
//! "Replicate—Pay {E}{E}{E}" ([CR 702.56a]): "you may pay [cost] any number of times". "A
//! player can't pay a cost without having the necessary resources to pay it fully"
//! ([CR 118.3]), so their energy bounds how many times.
//!
//! [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use vellum_engine::{DecisionKind, Zone, state::CounterKind};
use vellum_scenario::{Counters, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const BOLT: &str = names::REITERATING_BOLT;

const fn start(name: &'static str, energy: &'static [Counters]) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .battlefield(
            P1,
            &[
                props::GREEN_CREATURE.card,
                props::GREEN_WHITE_CREATURE.card,
                props::VANILLA.card,
            ],
        )
        .player_counters(P0, energy)
}

pub const REPLICATE_COUNTERS: &[Scenario] = &[
    start(
        "Replicating twice with seven energy leaves one and makes two copies",
        &[Counters {
            kind: CounterKind::Energy,
            count: 7,
        }],
    )
    .actions(&[
        ME.casts(BOLT),
        ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
        ME.targets(props::GREEN_CREATURE.card),
        ME.player_counters(CounterKind::Energy, 1),
        Resolve,
        ME.targets(props::GREEN_WHITE_CREATURE.card),
        ME.targets(props::VANILLA.card),
        Resolve,
        Resolve,
        Resolve,
        THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
        THEM.has(Zone::Graveyard, props::GREEN_WHITE_CREATURE.card, 1),
        THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
    ]),
    start(
        "A player with two energy is not asked to replicate",
        &[Counters {
            kind: CounterKind::Energy,
            count: 2,
        }],
    )
    .actions(&[
        ME.casts(BOLT),
        ME.targets(props::GREEN_CREATURE.card),
        Resolve,
        ME.player_counters(CounterKind::Energy, 2),
        THEM.has(Zone::Graveyard, props::GREEN_CREATURE.card, 1),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(names::REITERATING_BOLT, REPLICATE_COUNTERS)];
