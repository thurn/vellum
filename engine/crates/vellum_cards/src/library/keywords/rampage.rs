//! Rampage ([CR 702.23](https://yawgatog.com/resources/magic-rules/#R70223)), on Craw Giant, a
//! 6/4 with trample and rampage 2.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// A 6/4 with trample and rampage 2.
pub const GIANT: &str = names::CRAW_GIANT;
/// A 2/2 to block it.
const BEARS: &str = props::GREEN_CREATURE.card;

/// Blocked by three Grizzly Bears, Craw Giant gets +2/+2 for each blocker beyond the first,
/// +4/+4 in all, as the trigger resolves. The bonus counts the blockers as the trigger resolves
/// (CR 702.23b), so one returned to its owner's hand before then leaves +2/+2.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Craw Giant blocked by three creatures gets +4/+4")
        .battlefield(P0, &[GIANT])
        .battlefield(P1, &[BEARS, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            ME.pt(GIANT, 6, 4),
            Resolve,
            ME.pt(GIANT, 10, 8),
        ]),
    Scenario::new("Craw Giant's rampage counts the creatures blocking it as it resolves")
        .battlefield(P0, &[GIANT, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[props::REMOVAL.card])
        .battlefield(P1, &[BEARS, BEARS, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            // With an instant in hand, the attacker is given priority after attacking.
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            ME.casts(props::REMOVAL.card),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            Resolve,
            ME.pt(GIANT, 8, 6),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GIANT, SCENARIOS)];
