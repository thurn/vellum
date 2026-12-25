//! Energy: a replacement that adds one to what a player would get, and a count of the energy a
//! player paid or lost this turn.

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Counters, ME, Resolve, THEM, advance_to};

use crate::names;

const GENERATORIUM: &str = names::IZZET_GENERATORIUM;
const AMULET: &str = names::UNSTABLE_AMULET;

const fn energy(count: u32) -> &'static [Counters] {
    match count {
        2 => &[Counters {
            kind: CounterKind::Energy,
            count: 2,
        }],
        _ => &[Counters {
            kind: CounterKind::Energy,
            count: 4,
        }],
    }
}

const fn has_energy(count: u32) -> Action {
    ME.player_counters(CounterKind::Energy, count)
}

/// Player 0 casts Unstable Amulet, whose trigger says "you get {E}{E}".
const fn gets_two(name: &'static str, permanents: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, permanents)
        .hand(P0, &[AMULET])
        .interaction(&[AMULET])
}

/// "If you would get one or more {E}, you get that many plus one {E} instead." Each such effect
/// applies once to the event ([CR 614.5]): "A replacement effect doesn't invoke itself
/// repeatedly; it gets only one opportunity to affect an event or any modified events that may
/// replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
const PLUS_ONE: &[Scenario] = &[
    gets_two(
        "Two energy become three with a Generatorium",
        &[GENERATORIUM, names::MOUNTAIN, names::MOUNTAIN],
    )
    .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(3)]),
    gets_two(
        "Two energy become four with two Generatoriums",
        &[GENERATORIUM, GENERATORIUM, names::MOUNTAIN, names::MOUNTAIN],
    )
    .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(4)]),
    Scenario::new("An opponent's Generatorium adds no energy to yours")
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .battlefield(P1, &[GENERATORIUM])
        .hand(P0, &[AMULET])
        .interaction(&[AMULET])
        .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(2)]),
];

/// "Activate only if you've paid or lost four or more {E} this turn." counts every payment of the
/// turn, those made before the Generatorium entered too.
const SPENT_FOUR: &[Scenario] = &[
    Scenario::new("Two payments of two energy let the Generatorium draw a card")
        .battlefield(P0, &[GENERATORIUM, AMULET, AMULET])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.can_activate(GENERATORIUM, false),
            ME.activates(AMULET, 2),
            Resolve,
            has_energy(2),
            ME.can_activate(GENERATORIUM, false),
            ME.activates(AMULET, 2),
            // The energy is paid as the ability is activated, before it resolves.
            has_energy(0),
            ME.can_activate(GENERATORIUM, true),
            Resolve,
            ME.activates(GENERATORIUM, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Energy paid before the Generatorium entered counts")
        .battlefield(P0, &[AMULET, AMULET, names::ISLAND, names::MOUNTAIN])
        .hand(P0, &[GENERATORIUM])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(AMULET, 2),
            Resolve,
            ME.activates(AMULET, 2),
            Resolve,
            ME.casts(GENERATORIUM),
            Resolve,
            ME.activates(GENERATORIUM, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Energy paid this turn does not count on the next")
        .battlefield(P0, &[GENERATORIUM, AMULET, AMULET])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET])
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(AMULET, 2),
            Resolve,
            ME.activates(AMULET, 2),
            Resolve,
            ME.can_activate(GENERATORIUM, true),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(GENERATORIUM, false),
        ]),
    Scenario::new("Energy an opponent paid does not count")
        .battlefield(P0, &[AMULET, AMULET])
        .battlefield(P1, &[GENERATORIUM, names::MOUNTAIN])
        // To have priority: an instant to cast with it.
        .hand(P1, &[names::LIGHTNING_BOLT])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET, names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(AMULET, 2),
            Resolve,
            ME.activates(AMULET, 2),
            has_energy(0),
            THEM.can_activate(GENERATORIUM, false),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(GENERATORIUM, PLUS_ONE), (GENERATORIUM, SPENT_FOUR)];
