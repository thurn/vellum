//! Miracle that a permanent gives nonland cards in its controller's hand ([CR 702.94a]).
//!
//! [CR 702.94a]: https://yawgatog.com/resources/magic-rules/#R70294a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const MOLECULE: &str = names::MOLECULE_MAN;
const THINK: &str = names::THINK_TWICE;
const DIVINATION: &str = names::DIVINATION;
const TREASON: &str = names::ACT_OF_TREASON;
const GIANT: &str = names::HILL_GIANT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

const SCENARIOS: &[Scenario] = &[
    // The instant is cast on their turn, when a creature card could not be cast as usual.
    Scenario::new("a creature card drawn first on their turn is cast for the miracle it is given")
        .interaction(&[THINK, GIANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOLECULE, ISLAND, ISLAND])
        .hand(P0, &[THINK])
        .library(P0, &[GIANT, FOREST])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            ME.yes(),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GIANT),
            Resolve,
            ME.controls(GIANT, 1),
            ME.has(Zone::Hand, GIANT, 0),
        ]),
    Scenario::new("a given miracle that is declined leaves the card in hand")
        .interaction(&[THINK, GIANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOLECULE, ISLAND, ISLAND])
        .hand(P0, &[THINK])
        .library(P0, &[GIANT, FOREST])
        .actions(&[
            ME.casts(THINK),
            Resolve,
            ME.no(),
            stack(0),
            ME.has(Zone::Hand, GIANT, 1),
        ]),
    Scenario::new("a land drawn first is given no miracle, and neither is the card after it")
        .interaction(&[DIVINATION, GIANT])
        .battlefield(P0, &[MOLECULE, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[FOREST, GIANT])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, FOREST, 1),
            ME.has(Zone::Hand, GIANT, 1),
        ]),
    Scenario::new("the player who takes control of the giver has the miracle")
        .interaction(&[TREASON, THINK, GIANT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND])
        .battlefield(P1, &[MOLECULE])
        .hand(P0, &[TREASON, THINK])
        .library(P0, &[GIANT, FOREST])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.controls(MOLECULE, 1),
            THEM.controls(MOLECULE, 0),
            ME.casts(THINK),
            Resolve,
            ME.yes(),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GIANT),
            Resolve,
            ME.controls(GIANT, 1),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(MOLECULE, SCENARIOS)];
