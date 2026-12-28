//! Limits and requirements on whom creatures attack, among several opponents ([CR 508.1c],
//! [CR 508.1d]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to};

use super::{ADELINE, POD, REKI, URZA, attacks};
use crate::names;

const BEARS: &str = names::GRIZZLY_BEARS;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const GAMBIT: &str = names::ILLUSIONISTS_GAMBIT;
const MIRRI: &str = names::MIRRI_WEATHERLIGHT_DUELIST;
const XANTCHA: &str = names::XANTCHA_SLEEPER_AGENT;
const TRUCE: &str = names::TENUOUS_TRUCE;

/// In the added combat the creature removed from combat attacks if able, and can't attack the
/// player who cast the spell, so it attacks the third player.
pub const GAMBIT_REDIRECTS: &[Scenario] = &[POD
    .titled("Illusionist's Gambit turns an attacker on the third player")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[BEARS])
    .hand(P0, &[names::FOREST])
    .battlefield(P1, &[names::ISLAND; 4])
    .hand(P1, &[GAMBIT])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(BEARS),
        attacks(Player(P0), Player(P1)),
        advance_to(1, TurnStep::DeclareBlockers),
        Player(P0).passes(),
        // Nobody can respond, and the Bears must attack P2, so nothing is asked until P0 may play the
        // land.
        Player(P1).casts(GAMBIT),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(40),
        Player(P2).life(38),
    ])];

/// Once one creature attacks the player whose Mirri is tapped, another can attack only the third
/// player.
pub const MIRRI_SPARES_ONE: &[Scenario] = &[POD
    .titled("only one creature attacks the player whose Mirri is tapped")
    .interaction(&[ADELINE, URZA, REKI])
    .at(2, P1, TurnStep::PrecombatMain)
    .permanents(P0, &[Permanent::new(MIRRI).tapped()])
    .battlefield(P1, &[BEARS, SAMBAR])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        Player(P1).passes(),
        Player(P1).attacks_with(BEARS),
        attacks(Player(P1), Player(P0)),
        // The third player is all that is left to attack, so nothing is asked.
        Player(P1).attacks_with(SAMBAR),
        advance_to(2, TurnStep::PostcombatMain),
        Player(P0).life(38),
        Player(P2).life(38),
    ])];

/// Xantcha attacks each combat if able and can't attack her owner, so she attacks the third player.
pub const XANTCHA_SPARES_HER_OWNER: &[Scenario] = &[POD
    .titled("Xantcha attacks the player who is not her owner")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[XANTCHA])
    .battlefield(P0, &[names::SWAMP, names::MOUNTAIN, names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(XANTCHA),
        Resolve,
        Player(P0).chooses_player(Player(P1)),
        Player(P1).controls(XANTCHA, 1),
        advance_to(2, TurnStep::PostcombatMain),
        Player(P0).life(40),
        Player(P2).life(35),
    ])];

/// The enchanted opponent attacks a third player, which ends no truce.
pub const TRUCE_BETWEEN_TWO: &[Scenario] = &[POD
    .titled("an attack on a third player leaves Tenuous Truce")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[TRUCE])
    .battlefield(P0, &[names::PLAINS, names::PLAINS])
    .battlefield(P1, &[BEARS])
    .actions(&[
        Player(P0).casts(TRUCE),
        Player(P0).targets_player(Player(P1)),
        Resolve,
        advance_to(2, TurnStep::BeginningOfCombat),
        Player(P1).passes(),
        Player(P1).attacks_with(BEARS),
        attacks(Player(P1), Player(P2)),
        advance_to(2, TurnStep::PostcombatMain),
        Player(P2).life(38),
        Player(P0).controls(TRUCE, 1),
    ])];
