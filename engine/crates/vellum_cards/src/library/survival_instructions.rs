//! Instructions that extend what exists: a choice of cards "with different powers"
//! ([`vellum_card::Choose::different`]), a choice of which counter to put
//! ([`vellum_card::CounterEffect::AddCounterOfChoice`]), "put them onto the battlefield" of every card a
//! "one or more" graveyard trigger saw, and "a prime number of lands"
//! ([`vellum_card::Comparison::Prime`]).

use vellum_card::TurnStep;
use vellum_engine::DecisionKind;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to, stack};

use crate::names;

const RIP: &str = names::RIP_SPAWN_HUNTER;
const MODEL: &str = names::RELUCTANT_ROLE_MODEL;
const SHREDDER: &str = names::HEDGE_SHREDDER;
const ZIMONE: &str = names::ZIMONE_ALL_QUESTIONING;
const PRIMO: &str = "Primo, the Indivisible";
const BEARS: &str = names::GRIZZLY_BEARS;
const SCOUR: &str = names::TOME_SCOUR;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

/// Two cards of one power are offered until one of them is taken.
const DIFFERENT_POWERS: &[Scenario] =
    &[
        Scenario::new("Rip takes a creature card, and the other of its power is no longer offered")
            .interaction(&[SHREDDER])
            .permanents(P0, &[Permanent::new(RIP).tapped()])
            .library(P0, &[BEARS, BEARS, SHREDDER, FOREST, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::PostcombatMain),
                Resolve,
                ME.picks_up_to(BEARS),
                // Stopping, or the Vehicle card: the second creature card of power 2 is not there.
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.done_picking(),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Hand, SHREDDER, 0),
                ME.has(Zone::Library, BEARS, 1),
            ]),
    ];

const COUNTER_OF_CHOICE: &[Scenario] =
    &[
        Scenario::new("Reluctant Role Model gets the lifelink counter its controller chooses")
            .permanents(P0, &[Permanent::new(MODEL).tapped()])
            .actions(&[
                advance_to(1, TurnStep::PostcombatMain),
                Resolve,
                ME.chooses_counter(CounterKind::Lifelink),
                ME.counters(MODEL, CounterKind::Lifelink, 1),
                ME.counters(MODEL, CounterKind::Flying, 0),
            ]),
    ];

const MILLED_LANDS: &[Scenario] = &[Scenario::new(
    "Hedge Shredder puts every land card milled at once onto the battlefield tapped",
)
.interaction(&[SCOUR])
.battlefield(P0, &[SHREDDER, ISLAND])
.hand(P0, &[SCOUR])
.library(P0, &[FOREST, BEARS, FOREST, BEARS, BEARS, BEARS])
.actions(&[
    ME.casts(SCOUR),
    ME.targets_player(ME),
    Resolve,
    stack(1),
    Resolve,
    ME.controls(FOREST, 2),
    ME.tapped(FOREST, 2),
    ME.has(Zone::Graveyard, BEARS, 3),
])];

const PRIME_LANDS: &[Scenario] = &[
    Scenario::new("Zimone with two lands, one of them new, creates Primo with two counters")
        .permanents(P0, &[Permanent::new(ZIMONE).tapped()])
        .battlefield(P0, &[FOREST])
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.plays(ISLAND),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(PRIMO, 1),
            ME.counters(PRIMO, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Zimone with four lands creates nothing")
        .permanents(P0, &[Permanent::new(ZIMONE).tapped()])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.plays(ISLAND),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(PRIMO, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RIP, DIFFERENT_POWERS),
    (MODEL, COUNTER_OF_CHOICE),
    (SHREDDER, MILLED_LANDS),
    (ZIMONE, PRIME_LANDS),
];
