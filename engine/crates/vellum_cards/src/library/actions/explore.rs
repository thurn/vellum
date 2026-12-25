//! Explore ([CR 701.44](https://yawgatog.com/resources/magic-rules/#R70144)).

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::tokens::MAP_TOKEN;
use crate::{names, props};

/// A land card revealed goes to its controller's hand, a nonbasic one as a basic
/// ([CR 701.44a](https://yawgatog.com/resources/magic-rules/#R70144a)): "If a land card is
/// revealed this way, that player puts that card into their hand." The exploring creature
/// then gets no counter, and nothing is asked.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A creature that explores a nonbasic land gets no counter")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                ],
            )
            .hand(P0, &[names::GET_LOST])
            .library(P0, &[names::PLAINS])
            .permanents(
                P1,
                &[
                    Permanent::new(props::FLIER.card),
                    Permanent::new(props::FLIER.card),
                    Permanent::new(names::PLAINS),
                ],
            )
            .hand(P1, &[names::ISLAND])
            .library(P1, &[props::NONBASIC_LAND.card, names::ISLAND])
            .actions(&[
                Action::pass(P1),
                Action::cast(P0, names::GET_LOST),
                Action::activate(P1, MAP_TOKEN, 0),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(props::NONBASIC_LAND.card),
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P1,
                    card: props::FLIER.card,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
                Action::assert(Assertion::Library {
                    player: P1,
                    top: &[names::ISLAND],
                }),
            ]),
    ];

const LANTERN: &str = names::GLOWCAP_LANTERN;
const BEARS: &str = names::GRIZZLY_BEARS;

/// Bears equipped with a Lantern attack, with `library` on top of their controller's library.
const fn lantern(name: &'static str, library: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[LANTERN, BEARS, names::FOREST, names::FOREST])
        .library(P0, library)
}

/// "Equipped creature has "You may look at the top card of your library any time" and "Whenever
/// this creature attacks, it explores."" What a player knows is in no oracle's answers, so
/// `vellum_rules`' tests of the granted look cover the first ability.
pub const LANTERN_SCENARIOS: &[Scenario] = &[
    lantern(
        "The equipped creature that attacks explores a land into the hand",
        &[names::ISLAND, names::PLAINS],
    )
    .actions(&[
        ME.activates(LANTERN, 1),
        // Bears are the only creature to target.
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        ME.has(Zone::Hand, names::ISLAND, 1),
        ME.counters(BEARS, CounterKind::PlusOne, 0),
        ME.library_top(&[names::PLAINS]),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ]),
    lantern(
        "The equipped creature gets a counter for a nonland card before it deals damage",
        &[names::HILL_GIANT, names::PLAINS],
    )
    .actions(&[
        ME.activates(LANTERN, 1),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        ME.no(),
        ME.counters(BEARS, CounterKind::PlusOne, 1),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(17),
    ]),
    Scenario::new("A creature the Lantern isn't attached to attacks without exploring")
        .battlefield(P0, &[LANTERN, BEARS])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.has(Zone::Hand, names::ISLAND, 0),
            ME.library_top(&[names::ISLAND]),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(names::GET_LOST, SCENARIOS), (LANTERN, LANTERN_SCENARIOS)];
