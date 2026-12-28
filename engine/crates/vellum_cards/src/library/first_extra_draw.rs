//! A replacement of the first draw of each turn other than the first card drawn in a draw step
//! (`Draws::FirstExceptDrawStepFirst`).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::names;

const REED: &str = names::REED_RICHARDS_SMARTEST_MAN;
const THINK: &str = names::THINK_TWICE;
const DIVINATION: &str = names::DIVINATION;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

const SCENARIOS: &[Scenario] = &[
    Scenario::new("the first card drawn outside a draw step becomes four, and the next does not")
        .interaction(&[THINK])
        .battlefield(P0, &[REED, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[THINK, THINK])
        .library(P0, &[FOREST; 8])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            ME.has(Zone::Hand, FOREST, 4),
            ME.casts(THINK),
            Resolve,
            ME.has(Zone::Hand, FOREST, 5),
        ]),
    Scenario::new("of two cards drawn at once only the first becomes four")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[REED, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST; 8])
        .actions(&[ME.casts(DIVINATION), Resolve, ME.has(Zone::Hand, FOREST, 5)]),
    Scenario::new("the card of the draw step stays one, and a later draw that turn is four")
        .interaction(&[THINK])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[REED, ISLAND, ISLAND])
        .hand(P0, &[THINK])
        .library(P0, &[FOREST; 8])
        .library(P1, &[FOREST; 2])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, FOREST, 1),
            ME.casts(THINK),
            Resolve,
            ME.has(Zone::Hand, FOREST, 5),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(REED, SCENARIOS)];
