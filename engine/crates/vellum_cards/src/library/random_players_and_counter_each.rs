//! A player chosen at random whom a reflexive ability names as "that player"
//! ([`vellum_card::ChoiceEffect::PlayerAtRandom`], Strax, Sontaran Nurse), and a counter chosen on
//! each permanent with one more of that kind put on it or not
//! ([`vellum_card::ChoiceEffect::AddOneCounterEach`], The Caves of Androzani).

use vellum_engine::state::CounterKind::{Charge, Lore, PlusOne};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const STRAX: &str = names::STRAX_SONTARAN_NURSE;
const CAVES: &str = names::THE_CAVES_OF_ANDROZANI;
const ARTIFACT: &str = names::ORNITHOPTER;
const CREATURE: &str = props::GREEN_CREATURE.card;
const OTHER_CREATURE: &str = names::HILL_GIANT;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

const RANDOM_PLAYERS: &[Scenario] = &[
    Scenario::new("Strax fights a creature of the opponent drawn at random")
        .interaction(&[OTHER_CREATURE])
        .rolls(&[2])
        .battlefield(P0, &[STRAX, ARTIFACT, FOREST, FOREST])
        .battlefield(P1, &[OTHER_CREATURE])
        .actions(&[
            ME.activates(STRAX, 0),
            Resolve,
            Resolve,
            THEM.controls(OTHER_CREATURE, 0),
            Resolve,
            ME.counters(STRAX, PlusOne, 1),
        ]),
    Scenario::new("Strax fights its controller's creature when they are drawn at random")
        .interaction(&[OTHER_CREATURE])
        .rolls(&[1])
        .battlefield(P0, &[STRAX, ARTIFACT, OTHER_CREATURE, FOREST, FOREST])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.activates(STRAX, 0),
            Resolve,
            Resolve,
            ME.controls(OTHER_CREATURE, 0),
            THEM.controls(CREATURE, 1),
        ]),
    Scenario::new("Strax fights nothing when the player drawn controls no other creature")
        .interaction(&[OTHER_CREATURE])
        .rolls(&[1])
        .battlefield(P0, &[STRAX, ARTIFACT, FOREST, FOREST])
        .battlefield(P1, &[OTHER_CREATURE])
        .actions(&[
            ME.activates(STRAX, 0),
            Resolve,
            THEM.controls(OTHER_CREATURE, 1),
            ME.controls(STRAX, 1),
        ]),
];

/// Chapter II comes with the lore counter after the draw step of its controller's next turn.
const COUNTER_EACH: &[Scenario] = &[
    Scenario::new("The Caves of Androzani adds a counter to each permanent it is asked to")
        .permanents(
            P0,
            &[
                Permanent::new(CAVES).counters(Lore, 1),
                Permanent::new(CREATURE).counters(PlusOne, 1),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(FOREST).counters(Charge, 1)],
        )
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(CREATURE),
            ME.picks_up_to(FOREST),
            ME.counters(CREATURE, PlusOne, 2),
            THEM.counters(FOREST, Charge, 2),
        ]),
    Scenario::new("The Caves of Androzani leaves a permanent whose counter is declined")
        .permanents(
            P0,
            &[
                Permanent::new(CAVES).counters(Lore, 1),
                Permanent::new(CREATURE).counters(PlusOne, 1),
            ],
        )
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.done_picking(),
            ME.counters(CREATURE, PlusOne, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(STRAX, RANDOM_PLAYERS), (CAVES, COUNTER_EACH)];
