//! The two agents that need no search: the seeded [`RandomAgent`] and the [`PassAgent`].

use vellum_engine::{Choice, Decision, DecisionKind, Layout, Observation, Opt};

use crate::{Agent, AgentDecision};

/// Picks uniformly among the candidates, drawing each decision from its seed and the
/// decision's index ([`AgentDecision::rng`]), so a seed reproduces its games.
///
/// Once a turn is long ([`Observation::is_long_turn`]) it passes whenever it has priority. An
/// ability that costs {0} can be activated forever, and a player who passes only every second
/// time leaves such a turn to end by chance, usually after the turn's budget of decisions has
/// run out and the game has stalled. Passing resolves what is on the stack and ends the turn.
#[derive(Clone, Debug)]
pub struct RandomAgent {
    seed: u64,
}

impl RandomAgent {
    pub fn new(seed: u64) -> Self {
        Self { seed }
    }
}

impl<L: Layout> Agent<L> for RandomAgent {
    fn choose(&mut self, obs: Observation<'_, L>, d: &Decision<L>, at: AgentDecision) -> Choice {
        if d.kind == DecisionKind::Priority
            && obs.is_long_turn()
            && let Some(pass) = d.candidates.options().position(|o| o == Opt::Pass)
        {
            return Choice::at(pass);
        }
        Choice::at(at.rng(self.seed).below(d.len() as u64))
    }
}

/// Answers `Keep`, `Pass`, `No` or `Done` if the decision offers one, else its first candidate.
/// It keeps its opening hand and plays no land, so a deck facing it is a goldfish's opponent.
#[derive(Clone, Copy, Debug, Default)]
pub struct PassAgent;

impl<L: Layout> Agent<L> for PassAgent {
    fn choose(&mut self, _obs: Observation<'_, L>, d: &Decision<L>, _at: AgentDecision) -> Choice {
        let declines = d
            .candidates
            .options()
            .position(|o| matches!(o, Opt::Keep | Opt::Pass | Opt::No | Opt::Done));
        Choice::at(declines.unwrap_or(0))
    }
}
