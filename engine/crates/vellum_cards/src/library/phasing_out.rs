//! "Whenever one or more other permanents phase out" ([`vellum_card::TriggerEvent::PhasesOut`]) and
//! "that permanent phases in" of a delayed ability ([`vellum_card::KeywordEffect::PhaseIn`]).

use vellum_card::{CounterKind, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DOCTOR: &str = names::THE_WAR_DOCTOR;
const MOMENT: &str = names::THE_MOMENT;
const PANDORICA: &str = names::THE_PANDORICA;
const BEARS: &str = props::GREEN_CREATURE.card;
const CAT: &str = props::GREEN_WHITE_CREATURE.card;
/// "Up to X target creatures phase out."
const MARCH: &str = names::MARCH_OF_SWIRLING_MIST;
/// "Target artifact, creature, or land phases out."
const RIPPLE: &str = names::REALITY_RIPPLE;
/// "Destroy target artifact."
const SHATTER: &str = names::SHATTER;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// However many permanents phase out together, the ability triggers once (see [CR 603.2c]): "An
/// ability triggers only once each time its trigger event occurs."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
const PHASED_OUT: &[Scenario] = &[
    Scenario::new("Two creatures that phase out together give The War Doctor one time counter")
        .interaction(&[MARCH])
        .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, CAT])
        .hand(P0, &[MARCH])
        .actions(&[
            ME.casts(MARCH),
            ME.x(2),
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(CAT),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.controls(CAT, 0),
            stack(1),
            Resolve,
            ME.counters(DOCTOR, CounterKind::Time, 1),
        ]),
    // The ruling of October 13, 2023 says that the ability won't trigger here. It is wrong (see
    // CR 603.10b): "Abilities that trigger when a permanent phases out look back in time." The
    // ability triggers, and finds no War Doctor to put a counter on as it resolves.
    Scenario::new("The War Doctor phasing out beside another creature triggers for no counter")
        .interaction(&[MARCH])
        .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[MARCH])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(MARCH),
            ME.x(2),
            ME.target_count(2),
            // With the target count at two, the Bears are the only creature left to target.
            ME.targets(DOCTOR),
            Resolve,
            ME.controls(DOCTOR, 0),
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            stack(0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(DOCTOR, 1),
            ME.counters(DOCTOR, CounterKind::Time, 0),
        ]),
];

/// The untapped permanent waits through its controller's untap steps while The Pandorica stays
/// tapped, and phases in once the ability that triggers as it untaps or leaves resolves.
const HELD: &[Scenario] = &[
    Scenario::new("What The Pandorica holds phases in after it untaps")
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(PANDORICA, 1),
            Resolve,
            THEM.controls(BEARS, 0),
            // Its controller's untap step leaves it phased out.
            advance_to(2, TurnStep::End),
            THEM.controls(BEARS, 0),
            THEM.passes(),
            // The Pandorica untaps.
            ME.done_picking(),
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(PANDORICA, 0),
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.tapped(BEARS, 0),
        ]),
    Scenario::new("What The Pandorica holds phases in after it leaves the battlefield")
        .interaction(&[SHATTER])
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHATTER])
        .actions(&[
            ME.activates(PANDORICA, 1),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.casts(SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, PANDORICA, 1),
            THEM.controls(BEARS, 0),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("The Pandorica destroyed in response doesn't keep its target phased out")
        .interaction(&[SHATTER])
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(PANDORICA, 1),
            ME.casts(SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, PANDORICA, 1),
            Resolve,
            THEM.controls(BEARS, 0),
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("What The Pandorica holds is free in the next untap step once it phases out")
        .interaction(&[RIPPLE])
        .battlefield(P0, &[PANDORICA, PLAINS, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[RIPPLE])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(PANDORICA, 1),
            Resolve,
            ME.casts(RIPPLE),
            ME.targets(PANDORICA),
            Resolve,
            ME.controls(PANDORICA, 0),
            // Phasing out is neither untapping nor leaving the battlefield.
            stack(0),
            advance_to(2, TurnStep::Upkeep),
            THEM.controls(BEARS, 1),
        ]),
];

/// The attack counts the time counters, and the creature it damages is exiled instead of dying.
const ATTACKS: &[Scenario] = &[
    Scenario::new("The War Doctor exiles the creature its time counters destroy")
        .permanents(P0, &[Permanent::new(DOCTOR).counters(CounterKind::Time, 2)])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.attacks_with(DOCTOR),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("The War Doctor's time counters damage a player")
        .permanents(P0, &[Permanent::new(DOCTOR).counters(CounterKind::Time, 2)])
        .actions(&[
            ME.attacks_with(DOCTOR),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

/// The creature is untapped, and stays phased out through its controller's untap step until The
/// Moment leaves, which phases it in at once.
const UNTIL_IT_LEAVES: &[Scenario] = &[
    Scenario::new("The Moment keeps a creature phased out until it leaves the battlefield")
        .interaction(&[SHATTER])
        .battlefield(P0, &[MOMENT, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(BEARS).tapped()])
        .hand(P0, &[SHATTER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.activates(MOMENT, 1),
            Resolve,
            ME.controls(BEARS, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(BEARS, 0),
            ME.casts(SHATTER),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("The Moment destroyed in response untaps the creature and phases nothing out")
        .interaction(&[SHATTER])
        .battlefield(P0, &[MOMENT, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .permanents(P0, &[Permanent::new(BEARS).tapped()])
        .hand(P0, &[SHATTER])
        .actions(&[
            ME.activates(MOMENT, 1),
            ME.casts(SHATTER),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DOCTOR, PHASED_OUT),
    (DOCTOR, ATTACKS),
    (PANDORICA, HELD),
    (MOMENT, UNTIL_IT_LEAVES),
];
