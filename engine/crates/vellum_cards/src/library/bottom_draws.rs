//! "You draw cards from the bottom of your library rather than the top": each draw is still a
//! draw (see CR 121.1), of another card.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const RIVER: &str = names::RIVER_SONG;
const DRAW: &str = names::DIVINATION;

const SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Drawing two cards from the bottom takes the last card and then the one above it",
    )
    .interaction(&[DRAW])
    .battlefield(P0, &[RIVER, names::ISLAND, names::ISLAND, names::ISLAND])
    .hand(P0, &[DRAW])
    .library(
        P0,
        &[names::FOREST, names::PLAINS, names::SWAMP, names::MOUNTAIN],
    )
    .actions(&[
        ME.casts(DRAW),
        Resolve,
        ME.has(Zone::Hand, names::MOUNTAIN, 1),
        ME.has(Zone::Hand, names::SWAMP, 1),
        ME.library_top(&[names::FOREST, names::PLAINS]),
    ]),
    Scenario::new("An opponent still draws from the top")
        .interaction(&[DRAW])
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[RIVER])
        .hand(P0, &[DRAW])
        .library(
            P0,
            &[names::FOREST, names::PLAINS, names::SWAMP, names::MOUNTAIN],
        )
        .actions(&[
            ME.casts(DRAW),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Hand, names::PLAINS, 1),
            ME.library_top(&[names::SWAMP, names::MOUNTAIN]),
        ]),
    Scenario::new("The card for the turn comes from the bottom too")
        .battlefield(P1, &[RIVER])
        .library(P1, &[names::FOREST, names::PLAINS, names::MOUNTAIN])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.has(Zone::Hand, names::MOUNTAIN, 1),
            THEM.library_top(&[names::FOREST, names::PLAINS]),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RIVER, SCENARIOS)];
