//! What a resolution remembers: "the amount of {E} paid this way" ([CR 107.14]: "To pay {E}, a
//! player removes one energy counter from themselves."), "creatures tapped this way"
//! ([CR 701.26a]: "Only untapped permanents can be tapped.") and "put a card from among those
//! cards into your hand" ([CR 701.17c]: "An effect that refers to a milled card can find that
//! card in the zone it moved to from the library, as long as that zone is a public zone.").
//!
//! [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
//! [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
//! [CR 701.17c]: https://yawgatog.com/resources/magic-rules/#R70117c

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Permanent, Pick, Resolve, THEM, advance_to};

use crate::names;

const WHEEL: &str = names::WHEEL_OF_POTENTIAL;
const RAY: &str = names::SUPPRESSION_RAY;
const RIPPLES: &str = names::RIPPLES_OF_UNDEATH;
const BEARS: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
const BLADE: &str = names::HIRED_BLADE;
const BOLT: &str = names::LIGHTNING_BOLT;

const WHEEL_SCENARIOS: &[Scenario] = &[
    Scenario::new("Wheel of Potential paying seven lets an exiled land be played")
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[WHEEL, names::ISLAND])
        .library(P0, &[names::SWAMP; 8])
        .player_counters(
            P0,
            &[Counters {
                kind: CounterKind::Energy,
                count: 4,
            }],
        )
        .actions(&[
            ME.casts(WHEEL),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 7 }),
            ME.yes(),
            // A player with an empty hand is asked too.
            THEM.no(),
            ME.player_counters(CounterKind::Energy, 0),
            ME.has_cards(Zone::Hand, 7),
            ME.has(Zone::Exile, names::ISLAND, 1),
            ME.plays(names::ISLAND),
            ME.controls(names::ISLAND, 1),
        ]),
    Scenario::new("Wheel of Potential paying three makes each player draw three")
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[WHEEL, names::ISLAND])
        .hand(P1, &[BEARS])
        .library(P0, &[names::SWAMP; 4])
        .library(P1, &[names::FOREST; 4])
        .actions(&[
            ME.casts(WHEEL),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
            ME.yes(),
            THEM.yes(),
            ME.player_counters(CounterKind::Energy, 0),
            ME.has_cards(Zone::Hand, 3),
            ME.has(Zone::Exile, names::ISLAND, 1),
            THEM.has_cards(Zone::Hand, 3),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
];

const RAY_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Suppression Ray stuns a creature it tapped, not one tapped already")
            .interaction(&[LIONS])
            .battlefield(P0, &[names::PLAINS; 5])
            .permanents(P1, &[Permanent::new(BEARS).tapped()])
            .battlefield(P1, &[LIONS, BLADE])
            // The land to play keeps the game from passing on to P1's untap step, which would take the
            // counter off.
            .hand(P0, &[RAY, names::ISLAND])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Energy,
                    count: 1,
                }],
            )
            .actions(&[
                ME.casts(RAY),
                ME.targets_player(THEM),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.picks_up_to(LIONS),
                ME.player_counters(CounterKind::Energy, 0),
                THEM.counters(LIONS, CounterKind::Stun, 1),
                THEM.counters(BEARS, CounterKind::Stun, 0),
                THEM.counters(BLADE, CounterKind::Stun, 0),
            ]),
    ];

const RIPPLES_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Ripples of Undeath pays and takes one of the milled cards")
            .interaction(&[BOLT])
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[RIPPLES, names::SWAMP])
            .library(P0, &[names::SWAMP, BEARS, BOLT, names::ISLAND])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.picks(BEARS),
                ME.life(17),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Graveyard, BOLT, 1),
                ME.has(Zone::Graveyard, names::ISLAND, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WHEEL, WHEEL_SCENARIOS),
    (RAY, RAY_SCENARIOS),
    (RIPPLES, RIPPLES_SCENARIOS),
];
