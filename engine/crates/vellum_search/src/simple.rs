//! The two agents that need no search: the seeded [`RandomAgent`] and the [`PassAgent`].

use vellum_engine::{Choice, Decision, Layout, Observation, Opt};

use crate::{Agent, AgentDecision};

/// Picks uniformly among the candidates, drawing each decision from its seed and the
/// decision's index ([`AgentDecision::rng`]), so a seed reproduces its games.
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
    fn choose(&mut self, _obs: Observation<'_, L>, d: &Decision<L>, at: AgentDecision) -> Choice {
        Choice(at.rng(self.seed).below(d.len() as u64) as u16)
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
        Choice(declines.unwrap_or(0) as u16)
    }
}
