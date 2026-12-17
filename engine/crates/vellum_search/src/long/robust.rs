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
//!
//! The rollout policy rarely casts a counterspell or a discard spell at the one moment that
//! stops a plan, so a plan the opponent's Force of Will would stop still won nearly every
//! paired game, and plans proven against passing opponents were followed into losses. A world
//! therefore counts as a win for a plan, or for the search's answer, only if the agent wins the
//! game in which the opponent plays the rollout policy and also wins each game in which the
//! opponent instead gives one of its responses during the plan's turns ([`responses`]).

use vellum_engine::{Choice, Decision, DecisionKind, Layout, Observation, Scratch, Seat};

use super::paired::RolloutPair;
use super::plan::{PLAN_TURNS, Plan};
use super::{ITERATION_STEPS, LongSearch, WORLD_STEPS};
use crate::AgentDecision;
use crate::prove::threat::is_answer;

/// How many plans the prover is asked for at a planning point.
pub(super) const PLANS: usize = 4;

/// How many worlds each plan and the search's answer are played in.
const WORLDS: u64 = 16;

/// How many of the opponent's responses each plan and the search's answer are played against in
/// each world, besides the game the rollout policy plays for the opponent. In a Doomsday mirror
/// at a 3M-step decision, the 80 paired games without responses spent about 9,000 of the
/// comparison's 300,000 steps, so trying eight responses fits the budget many times over.
const RESPONSES: usize = 8;

impl<L: Layout> LongSearch<L> {
    /// Which of `plans`, each proven from `d`, the agent follows, or none to give `champion`,
    /// the search's answer to `d`: each played in up to [`WORLDS`] worlds within `budget`
    /// engine steps. Also the steps spent. Only worlds in which every game finished are
    /// counted, so with no such world the first plan is followed.
    pub(super) fn robust_plan(
        &mut self,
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
            let last_turn = obs.turn().number().saturating_add(PLAN_TURNS);
            for plan in plans {
                let mut plan = plan.clone();
                let observed = Observation::new(pair.world(), me);
                let won = match plan.follow(observed, d) {
                    // A first answer this world has no candidate for: the plan is not
                    // playable here.
                    None => Some(false),
                    Some(first) => {
                        let live = (!plan.is_done()).then_some(&plan);
                        wins_answered(&pair, first, live, me, last_turn, &mut scratch, limit)
                    }
                };
                world.push(won);
            }
            world.push(wins_answered(
                &pair,
                champion,
                None,
                me,
                last_turn,
                &mut scratch,
                limit,
            ));
            spent += scratch.counts.decision_work() - before;
            if world.iter().any(Option::is_none) {
                break;
            }
            for (total, won) in wins.iter_mut().zip(&world) {
                *total += u32::from(*won == Some(true));
            }
        }
        self.proving.scores.clone_from(&wins);
        let champion_wins = wins.pop().unwrap_or(0);
        // The first of the plans with the most wins.
        let best = (0..wins.len()).rev().max_by_key(|&i| wins[i]);
        let chosen = best.filter(|&i| wins[i] >= champion_wins);
        (chosen, spent)
    }
}

/// Whether `me` wins in `pair` after `first`, following `plan` while it is live: both the game
/// in which the opponent plays the rollout policy and, if `me` wins that one, each game in which
/// the opponent gives one of the [`responses`] it had in it and plays the rollout policy after.
/// None if the work ran out first ([`RolloutPair::wins_led`]).
fn wins_answered<L: Layout>(
    pair: &RolloutPair<'_, L>,
    first: Choice,
    plan: Option<&Plan<L>>,
    me: Seat,
    last_turn: u16,
    scratch: &mut Scratch<L>,
    limit: u64,
) -> Option<bool> {
    // Every decision the leader is asked, numbered in order. A leader's answer takes nothing
    // from the game's random stream, so a game replayed with the same answers asks the same
    // decisions in the same order up to the one answered differently.
    let mut asked = 0u32;
    let mut live = plan.cloned();
    let mut found = Responses::default();
    let won = pair.wins_led(first, scratch, limit, |o, d| {
        asked += 1;
        if d.decider != me {
            found.note(asked, o, d, me, last_turn);
            return None;
        }
        follow_live(&mut live, me, o, d)
    })?;
    crate::mcts::count_rollout();
    if !won {
        return Some(false);
    }
    for (at, response) in found.tried() {
        let mut asked = 0u32;
        let mut live = plan.cloned();
        let won = pair.wins_led(first, scratch, limit, |o, d| {
            asked += 1;
            if asked == at {
                return Some(response);
            }
            follow_live(&mut live, me, o, d)
        })?;
        crate::mcts::count_rollout();
        if !won {
            return Some(false);
        }
    }
    Some(true)
}

/// The opponent's responses found in one paired game: at each of its own priorities before the
/// end of turn `last_turn` (the agent's next turn, as far as the prover looked), each candidate
/// that casts a spell or activates an ability ([`is_answer`]), numbered by the decision it was
/// found at. Responses to a spell or ability of the agent's on top of the stack come first,
/// since a proof assumed the opponent passed them; then those at the opponent's other
/// priorities, such as a discard spell in its own main phase.
#[derive(Default)]
struct Responses {
    on_stack: Vec<(u32, Choice)>,
    other: Vec<(u32, Choice)>,
}

impl Responses {
    /// Records the responses at decision number `asked`, `d`, if it is one of the opponent's
    /// priorities in the plan's turns.
    fn note<L: Layout>(
        &mut self,
        asked: u32,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        me: Seat,
        last_turn: u16,
    ) {
        if d.kind != DecisionKind::Priority
            || d.decider != d.player
            || obs.turn().number() > last_turn
            || self.on_stack.len() >= RESPONSES
        {
            return;
        }
        let mine_on_top = (obs.stack().last()).is_some_and(|entry| entry.controller() == me);
        let list = if mine_on_top {
            &mut self.on_stack
        } else {
            &mut self.other
        };
        for i in 0..d.len() {
            let Ok(i) = u16::try_from(i) else { break };
            if list.len() < RESPONSES && is_answer(d, Choice(i)) {
                list.push((asked, Choice(i)));
            }
        }
    }

    /// At most [`RESPONSES`] responses to try, those to the agent's spells and abilities first.
    fn tried(self) -> impl Iterator<Item = (u32, Choice)> {
        (self.on_stack.into_iter())
            .chain(self.other)
            .take(RESPONSES)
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
