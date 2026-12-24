//! "Whenever you get one or more {E}" (`TriggerEvent::GetsCounters`): an ability triggers
//! once for all the {E} got at one time ([CR 603.2c]): "An ability triggers only once each
//! time its trigger event occurs." Emissary of Soulfire's entry gives {E}{E}{E} at once.
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const REVOLT: &str = names::AETHER_REVOLT;
const EMISSARY: &str = names::EMISSARY_OF_SOULFIRE;

/// One trigger deals as much damage as the {E} got. With a permanent of its controller gone
/// this turn, the same enchantment's revolt adds 2 to that damage.
pub const GETS_ENERGY: &[Scenario] = &[
    Scenario::new("Three energy at once makes Aether Revolt deal 3 damage once")
        .interaction(&[EMISSARY])
        .battlefield(P0, &[REVOLT, names::PLAINS, names::PLAINS, names::ISLAND])
        .hand(P0, &[EMISSARY])
        .actions(&[
            ME.casts(EMISSARY),
            Resolve,
            Resolve,
            ME.player_counters(CounterKind::Energy, 3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Revolt adds 2 to Aether Revolt's damage after Polluted Delta leaves")
        .interaction(&[EMISSARY, names::POLLUTED_DELTA])
        .battlefield(
            P0,
            &[REVOLT, names::PLAINS, names::PLAINS, names::POLLUTED_DELTA],
        )
        .hand(P0, &[EMISSARY])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.activates(names::POLLUTED_DELTA, 0),
            Resolve,
            ME.picks_up_to(names::ISLAND),
            ME.casts(EMISSARY),
            Resolve,
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(names::AETHER_REVOLT, GETS_ENERGY)];
