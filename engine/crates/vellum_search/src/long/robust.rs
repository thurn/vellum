//! The choice between proven plans and the search's own answer at a planning point
//! ([`Options::prove`](super::Options::prove)).
//!
//! The win prover answers every opponent's decision with a pass, so a plan it proves can lose
//! to a response the opponent really has: a discard spell cast while the plan's key card waits
//! in hand, say. At a planning point the agent therefore asks the prover for several plans that
//! differ in their first answer or their pile, and plays each of them, and the search's own
//! answer, in the same worlds dealt from its observation with the same random streams
//! ([`super::paired`]). In those games the opponent plays the rollout policy, and the agent
//! follows the plan while each next answer is among its candidates, then plays the rollout
//! policy too. The plan with the most wins is followed if it wins at least as often as the
//! search's answer, the first proof found among equals.

use vellum_engine::{Choice, Decision, Layout, Observation, Scratch};

use super::plan::Plan;
use super::{ITERATION_STEPS, LongSearch, WORLD_STEPS};
use crate::AgentDecision;

/// How many plans the prover is asked for at a planning point.
pub(super) const PLANS: usize = 4;

/// How many worlds each plan and the search's answer are played in.
const WORLDS: u64 = 16;

impl<L: Layout> LongSearch<L> {
    /// Which of `plans`, each proven from `d`, the agent follows, or none to give `champion`,
    /// the search's answer to `d`: each played in up to [`WORLDS`] worlds within `budget`
    /// engine steps. Also the steps spent. Only worlds in which every game finished are
    /// counted, so with no such world the first plan is followed.
    pub(super) fn robust_plan(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
        plans: &[Plan<L>],
        champion: Choice,
        budget: u64,
    ) -> (Option<usize>, u64) {
        let me = d.decider;
        let rollouts = self.paired_rollouts(obs, decision);
        // The champion's answer is last.
        let mut wins = vec![0u32; plans.len() + 1];
        let mut scratch = Scratch::unchecked();
        // Dealing one world and making a playable copy for each game in it.
        let deal = WORLD_STEPS + ITERATION_STEPS * wins.len() as u64;
        let mut spent = 0;
        let mut world = Vec::with_capacity(wins.len());
        for index in 0..WORLDS {
            if crate::stop::ended() || budget.saturating_sub(spent) < deal {
                break;
            }
            spent += deal;
            let pair = rollouts.sample(index);
            let before = scratch.counts.decision_work();
            let limit = before + (budget - spent);
            world.clear();
            for plan in plans {
                let mut plan = plan.clone();
                let observed = Observation::new(pair.world(), me);
                let won = match plan.follow(observed, d) {
                    // A first answer this world has no candidate for: the plan is not
                    // playable here.
                    None => Some(false),
                    Some(first) => {
                        let mut live = (!plan.is_done()).then_some(plan);
                        pair.wins_led(first, &mut scratch, limit, |o, d| {
                            follow_live(&mut live, me, o, d)
                        })
                    }
                };
                world.push(won);
            }
            world.push(pair.wins_led(champion, &mut scratch, limit, |_, _| None));
            spent += scratch.counts.decision_work() - before;
            if world.iter().any(Option::is_none) {
                break;
            }
            for _ in 0..world.len() {
                crate::mcts::count_rollout();
            }
            for (total, won) in wins.iter_mut().zip(&world) {
                *total += u32::from(*won == Some(true));
            }
        }
        let champion_wins = wins.pop().unwrap_or(0);
        // The first of the plans with the most wins.
        let best = (0..wins.len()).rev().max_by_key(|&i| wins[i]);
        let chosen = best.filter(|&i| wins[i] >= champion_wins);
        (chosen, spent)
    }
}

/// The answer to `d` of the plan in `live`, while it is live: at `me`'s own decisions with a
/// choice, in a paired game or in the real one ([`LongSearch::follow_plan`]). The plan is dropped once a
/// decision's candidates do not have its next answer, and once its last answer is given.
pub(super) fn follow_live<L: Layout>(
    live: &mut Option<Plan<L>>,
    me: vellum_engine::Seat,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<Choice> {
    if d.decider != me || d.len() < 2 {
        return None;
    }
    let plan = live.as_mut()?;
    let choice = if d.decider == d.player {
        plan.follow(obs, d)
    } else {
        None
    };
    if choice.is_none() || plan.is_done() {
        *live = None;
    }
    choice
}
