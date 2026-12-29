//! "As long as an opponent controls more lands than you": a static ability whose condition compares
//! the most permanents that any one opponent controls ([`vellum_card::Amount::Most`]) with yours,
//! as Verge Rangers' does.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::ME;

use crate::names;

const VERGE: &str = names::VERGE_RANGERS;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

/// Each scenario that counts the options of a priority has a land in hand, because a player whose
/// only option is to pass is not asked: passing and that land are two, and the land on top a third.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("The land on top may be played while an opponent controls more lands")
        .battlefield(P0, &[VERGE, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[ISLAND])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[
            ME.deciding(DecisionKind::Priority, 3),
            ME.plays(PLAINS),
            ME.controls(PLAINS, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("The land on top may not be played while the players control as many lands")
        .battlefield(P0, &[VERGE, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[ISLAND])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Two opponents' lands are never counted together against yours")
        .seats(3)
        .battlefield(P0, &[VERGE, FOREST])
        .battlefield(P1, &[ISLAND])
        .battlefield(P2, &[ISLAND])
        .hand(P0, &[ISLAND])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("One of two opponents controlling more lands than you is enough")
        .seats(3)
        .battlefield(P0, &[VERGE, FOREST])
        .battlefield(P2, &[ISLAND, ISLAND])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[ME.plays(PLAINS), ME.controls(PLAINS, 1)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(VERGE, SCENARIOS)];
