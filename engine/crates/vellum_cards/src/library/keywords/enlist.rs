//! Enlist ([CR 702.154](https://yawgatog.com/resources/magic-rules/#R702154)), on Coalition
//! Skyknight, a 2/2 flier with enlist.

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::names;

/// A 2/2 flier with enlist.
pub const SKYKNIGHT: &str = names::COALITION_SKYKNIGHT;
/// A 3/3 to tap for enlist.
const GIANT: &str = names::HILL_GIANT;

/// Coalition Skyknight attacks and taps Hill Giant for enlist; the reflexive trigger gives it
/// +3/+0 until end of turn and it deals 5 combat damage (CR 702.154a).
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Coalition Skyknight enlists a 3-power creature and deals 5")
            .battlefield(P0, &[SKYKNIGHT, GIANT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SKYKNIGHT),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                ME.chooses(DecisionKind::ChooseObject, GIANT),
                ME.tapped(GIANT, 1),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
                ME.pt(SKYKNIGHT, 5, 2),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(SKYKNIGHT, 2, 2),
            ]),
    ];
