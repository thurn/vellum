//! Counters distributed among untargeted permanents as a spell resolves
//! ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)).

use vellum_engine::DecisionKind;
use vellum_engine::state::CounterKind;
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

pub(super) const WAVE: &str = names::CRASHING_WAVE;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

/// P0 gives the creature being asked about `n` of the counters.
const fn share(n: u64) -> Action {
    ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
}

/// Crashing Wave taps its targets, then distributes three stun counters among the creatures
/// that are tapped by then, targets or not. The caster chooses the shares as it resolves (see
/// CR 608.2d): "the player chooses the amount and division such that each chosen player or
/// object receives at least one of whatever is being divided."
///
/// The Forest in hand keeps the turn from ending, as the next untap step would remove a counter
/// from each creature.
pub const DISTRIBUTE: &[Scenario] = &[
    Scenario::new("counters go to creatures tapped before the spell and to its target")
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .permanents(
            P1,
            &[
                Permanent::new(BEARS),
                Permanent::new(WOLF).tapped(),
                Permanent::new(SAMBAR).tapped(),
                Permanent::new(FLIER),
            ],
        )
        .hand(P0, &[WAVE, names::FOREST])
        .actions(&[
            ME.casts(WAVE),
            ME.x(1),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            // The last creature gets the counter left without a question.
            share(1),
            share(1),
            THEM.tapped(BEARS, 1),
            THEM.tapped(FLIER, 0),
            THEM.counters(BEARS, CounterKind::Stun, 1),
            THEM.counters(WOLF, CounterKind::Stun, 1),
            THEM.counters(SAMBAR, CounterKind::Stun, 1),
            THEM.counters(FLIER, CounterKind::Stun, 0),
        ]),
    Scenario::new("the only tapped creature gets every counter")
        .battlefield(P0, &[names::ISLAND, names::ISLAND])
        .permanents(P1, &[Permanent::new(BEARS), Permanent::new(WOLF).tapped()])
        .hand(P0, &[WAVE, names::FOREST])
        .actions(&[
            // Two Islands leave nothing for X, so it is 0 without a question.
            ME.casts(WAVE),
            Resolve,
            ME.yes(),
            THEM.counters(WOLF, CounterKind::Stun, 3),
            THEM.counters(BEARS, CounterKind::Stun, 0),
        ]),
];
