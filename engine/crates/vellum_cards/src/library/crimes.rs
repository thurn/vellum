//! Crimes ([CR 700.13]) and spells cast or copied ([CR 707.10]).
//!
//! [CR 700.13]: https://yawgatog.com/resources/magic-rules/#R70013
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const BOLT: &str = names::LIGHTNING_BOLT;
const HUSTLER: &str = names::BLOOD_HUSTLER;
const SAMBAR: &str = props::VANILLA.card;

/// Targeting the opponent and then a creature the opponent controls are two crimes in one
/// turn, and "This ability triggers only once each turn" lets the first alone trigger Blood
/// Hustler's ability.
pub const CRIMES: &[Scenario] =
    &[
        Scenario::new("Blood Hustler gets one counter for two crimes in a turn")
            .interaction(&[BOLT])
            .battlefield(P0, &[HUSTLER, names::MOUNTAIN, names::MOUNTAIN])
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P1, &[SAMBAR])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.counters(HUSTLER, CounterKind::PlusOne, 1),
                THEM.life(17),
                ME.casts(BOLT),
                ME.targets(SAMBAR),
                Resolve,
                THEM.has(Zone::Graveyard, SAMBAR, 1),
                ME.counters(HUSTLER, CounterKind::PlusOne, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(names::BLOOD_HUSTLER, CRIMES)];
