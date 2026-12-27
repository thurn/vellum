//! Frenzy ([CR 702.68](https://yawgatog.com/resources/magic-rules/#R70268)), which Frenzy Sliver, a
//! 1/1, gives to every Sliver creature.

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

/// "All Sliver creatures have frenzy 1."
const FRENZY: &str = names::FRENZY_SLIVER;

/// An unblocked Sliver gets +1/+0 as blockers are declared, and a blocked one does not. Two
/// instances trigger separately ([CR 702.68b]): "If a creature has multiple instances of frenzy,
/// each triggers separately."
///
/// [CR 702.68b]: https://yawgatog.com/resources/magic-rules/#R70268b
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Frenzy gives an unblocked Sliver +1/+0")
        .battlefield(P0, &[FRENZY])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FRENZY),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.pt(FRENZY, 2, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Two instances of frenzy trigger separately")
        .battlefield(P0, &[FRENZY, FRENZY])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FRENZY),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    Scenario::new("Frenzy does not trigger for a blocked Sliver")
        .battlefield(P0, &[FRENZY])
        .battlefield(P1, &[names::WALL_OF_STONE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FRENZY),
            THEM.chooses(DecisionKind::Blocker, names::WALL_OF_STONE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.pt(FRENZY, 1, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(FRENZY, SCENARIOS)];
