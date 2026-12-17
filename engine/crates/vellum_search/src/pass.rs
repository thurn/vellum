use vellum_engine::{Choice, Decision, Layout, Observation, Opt};

use crate::{Agent, AgentDecision};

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
