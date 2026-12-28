//! Recruit ([CR 701.70](https://yawgatog.com/resources/magic-rules/#R70170)).

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const INSTRUCTOR: &str = names::PATIENT_INSTRUCTOR;
const NARSET: &str = names::NARSET_PARTER_OF_VEILS;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SOLDIER: &str = "Human Soldier Token";

/// Recruit creates a Human Soldier only for a nonland card discarded
/// ([CR 701.70a](https://yawgatog.com/resources/magic-rules/#R70170a)): "'Recruit' means 'Draw a
/// card, then discard a card. If you discarded a nonland card this way, create a 1/1 white Human
/// Soldier creature token.'"
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Recruiting creates a Human Soldier for a nonland card discarded, not for a land",
    )
    .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
    .hand(P0, &[INSTRUCTOR, INSTRUCTOR, props::VANILLA.card])
    .library(P0, &[ISLAND, FOREST, ISLAND])
    .actions(&[
        ME.casts(INSTRUCTOR),
        Resolve,
        Resolve,
        ME.picks(props::VANILLA.card),
        ME.has(Zone::Graveyard, props::VANILLA.card, 1),
        ME.controls(SOLDIER, 1),
        ME.casts(INSTRUCTOR),
        Resolve,
        Resolve,
        ME.picks(ISLAND),
        ME.has(Zone::Graveyard, ISLAND, 1),
        ME.controls(SOLDIER, 1),
        THEM.controls(SOLDIER, 0),
    ]),
    // "Each opponent can't draw more than one card each turn." The first recruit draws that card
    // and discards it, so the second draws nothing, has nothing to discard and creates nothing.
    Scenario::new("Recruiting with no card to draw and an empty hand creates no Human Soldier")
        .interaction(&[NARSET])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[NARSET])
        .hand(P0, &[INSTRUCTOR, INSTRUCTOR])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(INSTRUCTOR),
            Resolve,
            Resolve,
            ME.picks(ISLAND),
            ME.controls(SOLDIER, 0),
            ME.casts(INSTRUCTOR),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, ISLAND, 0),
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.controls(SOLDIER, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(INSTRUCTOR, SCENARIOS)];
