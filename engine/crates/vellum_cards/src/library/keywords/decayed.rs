//! Decayed ([CR 702.147](https://yawgatog.com/resources/magic-rules/#R702147)), on Jadar,
//! Ghoulcaller of Nephalia, whose end-step trigger creates a 2/2 black Zombie creature token
//! with decayed.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::names;

/// Creates a 2/2 black Zombie token with decayed at end step if you control none.
pub const JADAR: &str = names::JADAR_GHOULCALLER_OF_NEPHALIA;
const ZOMBIE: &str = "Zombie Token";

/// Jadar creates a decayed Zombie token at end step; on the next turn it attacks, deals 2
/// damage, and its delayed sacrifice triggers and sacrifices it at end of combat (CR 702.147a).
pub const SCENARIOS: &[Scenario] = &[Scenario::new(
    "Jadar makes a decayed Zombie, which attacks and is sacrificed at end of combat",
)
.at(1, P0, TurnStep::PostcombatMain)
.battlefield(P0, &[JADAR])
.actions(&[
    advance_to(1, TurnStep::End),
    Resolve,
    ME.has(Zone::Battlefield, ZOMBIE, 1),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(ZOMBIE),
    ME.answers(DecisionKind::Attacker, Pick::Done),
    stack(1),
    Resolve,
    advance_to(3, TurnStep::EndOfCombat),
    THEM.life(18),
    stack(1),
    Resolve,
    ME.has(Zone::Battlefield, ZOMBIE, 0),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(JADAR, SCENARIOS)];
