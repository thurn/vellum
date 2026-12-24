//! Permanents that one effect puts onto the battlefield under several players' control.

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Player, Resolve, stack};

use super::{ADELINE, POD, REKI, URZA};
use crate::names;

const KAMBAL: &str = names::KAMBAL_PROFITEERING_MAYOR;
const MANDRILL: &str = names::ELEPHANT_MANDRILL;
const FOOD: &str = "Food Token";

/// "Each player creates a Food token" is one event for all three players, so Kambal's ability,
/// which triggers only once each turn, copies the Food of both opponents.
pub const FOOD_FOR_EACH_PLAYER: &[Scenario] = &[POD
    .titled("Kambal copies the tokens that two opponents created together")
    .interaction(&[ADELINE, URZA, REKI, MANDRILL])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[KAMBAL])
    .battlefield(P1, &[names::FOREST; 3])
    .hand(P1, &[MANDRILL])
    .actions(&[
        Player(P1).casts(MANDRILL),
        Resolve,
        Resolve,
        Player(P1).controls(FOOD, 1),
        Player(P0).controls(FOOD, 1),
        Player(P0).chooses(DecisionKind::TriggerOrder, KAMBAL),
        stack(2),
        Resolve,
        Resolve,
        stack(1),
        Resolve,
        Player(P0).controls(FOOD, 3),
        Player(P0).tapped(FOOD, 2),
        Player(P0).life(42),
        Player(P1).life(38),
    ])];
