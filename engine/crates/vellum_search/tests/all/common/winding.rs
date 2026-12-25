//! A random player whose turns end.

use vellum_engine::{Choice, Decision, Layout, Observation, Opt};
use vellum_search::{Agent, AgentDecision, RandomAgent};

/// Decisions one turn may have made before a [`Winding`] player only passes, the number at
/// which the rollout policy stops casting and activating (`RUNAWAY_TURN_DECISIONS` in
/// `vellum_search`). It is above a rollout's budget for a turn, so a game that stays within
/// that budget goes as it does with [`RandomAgent`] alone.
const LONG_TURN: u16 = 1000;

/// A [`RandomAgent`] that passes whenever it has priority in a turn that has had [`LONG_TURN`]
/// decisions, and answers every other decision at random.
///
/// A player with an ability that costs {0} activates it about as often as it passes, and gets
/// priority again each time the ability resolves, so random choices can go on for tens of
/// thousands of decisions in one turn. That is the player's choice and no fault of a card. A
/// loop that goes on while its players pass is a fault, and still spends the turn's budget.
pub struct Winding(RandomAgent);

impl Winding {
    /// One for each of two seats, choosing as [`super::agents`] do in a turn of usual length.
    pub fn pair(seed: u64) -> [Self; 2] {
        super::agents(seed).map(Self)
    }
}

impl<L: Layout> Agent<L> for Winding {
    fn choose(&mut self, obs: Observation<'_, L>, d: &Decision<L>, at: AgentDecision) -> Choice {
        if obs.shown().budgets().decisions >= LONG_TURN
            && let Some(pass) = d.candidates.options().position(|o| o == Opt::Pass)
        {
            return Choice::at(pass);
        }
        self.0.choose(obs, d, at)
    }
}
