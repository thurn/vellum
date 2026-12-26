//! The long-think searcher: one Monte Carlo tree search with every axis the long-think
//! arena varied (docs/longthink-run-003.md; the arena is retired),
//! so that its entrants differ in one setting at a time. The ladder's champion and its
//! challengers are its settings. [`Mcts`](crate::Mcts), the
//! UI's quick opponent, stays as it is.
//!
//! - **Method.** [`Method::Pimc`] searches a fixed number of worlds, each sampled once at the
//!   root and searched by a tree of its own (perfect-information Monte Carlo, as `Mcts`).
//!   [`Method::Ismcts`] samples a fresh world every iteration into trees keyed by what the
//!   deciding player can tell apart (single-observer information-set MCTS, Cowling, Powley &
//!   Whitehouse 2012), so a million iterations see a million worlds, and the searcher never
//!   learns the order of its own library.
//! - **Sight.** What a world may keep of the truth: nothing hidden ([`Sight::Hidden`]),
//!   every hand ([`Sight::Hands`]) or everything ([`Sight::Omniscient`]).
//! - **Leaf.** A new node is scored by a rollout to the end of the game
//!   ([`Leaf::Rollout`]), one cut off after some turns and evaluated ([`Leaf::Cutoff`]), or
//!   the board evaluation alone ([`Leaf::Eval`]). Rollouts draw each move by a softmax over
//!   the greedy policy's scores ([`ROLLOUT_TEMPERATURE`]), so that a world the search knows
//!   still offers more than one game.
//! - **Knowledge.** The card values the rollout policy and the evaluation read
//!   ([`Knowledge`]).
//! - **Scores.** A win scores more the sooner it comes and a loss more the later
//!   ([`TURN_DISCOUNT`]), so that a decided position still has a best move. With
//!   [`Options::bonus`] speed is worth at most [`SPEED_WEIGHT`]` / 2` of a win instead.
//! - **Work.** A budget is engine steps, not iterations: every decision `next` returns or
//!   settles itself, in the tree or a rollout, plus what copying the root, dealing a world
//!   and an evaluation cost in steps' time ([`ITERATION_STEPS`], [`WORLD_STEPS`],
//!   [`EVAL_STEPS`]). So a full rollout (about 360
//!   steps from a mid-game position) and an evaluation (one) are charged what they cost,
//!   and every leaf compares at matched CPU, deterministically: a seed reproduces a move on
//!   any machine.
//!
//! Every tree's children are keyed by the action as the searcher tells it apart, not by its
//! index: an option naming a card it knew at the root keys by its slot; one naming a card it
//! sees only in this world (one it drew) or one the option shows (the opponent's spell from
//! hand) by the card; one naming a card it cannot see (a face-down permanent) by its slot.
//! So the same action in two worlds is one child, and the searcher never plans on a card it
//! would not know. A child counts the times it was available as well as visited, and
//! UCB1 reads the former (ISMCTS's availability count). Even a fixed world can offer
//! different actions after a flip, roll or random pick, sampled anew on each visit.
//!
//! The trees grow in rounds, spread over threads; after each round the search stops once the
//! candidate visited most could not be overtaken at the rate iterations have cost so far. A
//! decision asked straight after the last, with nothing learned between, keeps its trees,
//! as `Mcts` does; their visits count toward the budget at what they cost.

use vellum_engine::{Large, Layout, SlotId, Small};

use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Bitboard, Choice, Decision, DecisionKind, GameTable, Observation, Opt, Replay, Scratch, Seat,
    State, Step, observe,
};

use crate::combat;
use crate::eval::{Values, evaluate, first_two};
use crate::mcts::smart;
use crate::rollout::{RolloutPolicy, Softmax};
use crate::trees::{Kept, deal, decision_seeds};
use crate::{Agent, AgentDecision, ExpertAgent, Search, Sight, Widen};

mod adaptive;
mod paired;
mod plan;
pub use plan::ProverStats;
mod answer;
mod family;
mod prior;
mod robust;
mod rounds;
mod score;
#[cfg(test)]
mod tests;
mod trace;
mod tree;
mod turn;
mod wide;
use adaptive::Adaptive;
pub use adaptive::{AdaptiveReport, DecisionClass, Ending, Escalation};
pub use answer::guarded;
pub use family::{Family, Leaf, Method, Miniature, Options, Settings};
pub use paired::{PAIRED_ERRORS, PairedRollouts, PairedScores, RolloutPair};
pub use rounds::AnchorCheck;
use rounds::{
    Plan, Stop, by_means, check, grow_parallel, leader, mean_and_error, root_stats, settled, totals,
};
pub use score::value;
use score::{Scoring, discount, engine_steps};
use trace::{Capture, Charges};
pub use trace::{Phases, TreeReport, Visits};
pub(crate) use tree::names_slot;
use tree::{Node, Tree, keys, with_slot};
pub use turn::TurnReport;
#[doc(hidden)]
pub use turn::turn_replayed;

/// Engine steps charged for dealing a world: a state copy and a shuffle. Measured
/// 2026-11-06 over 20 greedy mirror games' positions: 1.27 µs a world, 0.5 µs a step.
pub const WORLD_STEPS: u64 = 3;

/// Engine steps charged for an evaluation: a pass over the battlefield and the hands.
/// Measured as [`WORLD_STEPS`]: 0.29 µs, rounded up to a step.
pub const EVAL_STEPS: u64 = 1;

/// Engine steps charged for an iteration's copy of the root, so that none costs nothing: an
/// action that ends the game at once counts no step of the engine's.
pub const ITERATION_STEPS: u64 = 1;

/// The softmax temperature of the search's rollouts, in the rollout policy's score points
/// ([`Softmax`]). Measured 2026-11-06 over 600 WU mirror games against greedy: at 10 the
/// softmax policy wins 50%, as strong as greedy, while 16 rollouts from a known position all
/// end alike in 44% of positions, against 75% for greedy rollouts; at 20 it wins 45%.
pub const ROLLOUT_TEMPERATURE: f64 = 10.0;

/// The UCT exploration constant, as `Mcts`'s.
const EXPLORATION: f64 = 0.7;

/// The rounds a decision's work is spent in, the stop checked after each.
const ROUNDS: u64 = 16;

/// The fewest engine steps a tree's rollout may take in a game of more than two players
/// before it stops and the position is evaluated, where the tree's share of the decision's
/// work is less. A rollout there otherwise stops at the tree's share, so that every tree's
/// first iteration, which always runs, costs no more than the tree was given. A rollout from
/// the start of a four-player Commander game took some 3,500 steps, so without the cap every
/// one of the 72 trees spent that: about 250,000 steps a decision, whatever the budget, and
/// 5 to 15 seconds. A game of two is never cut off.
const ROLLOUT_FLOOR: u64 = 1_000;

/// The rounds an anchored search grows freely before the rest goes to its choice and
/// the default answer alone.
const FREE_ROUNDS: u64 = ROUNDS * 3 / 4;

/// The least lead in mean reward over the default answer that lets an anchored search play its
/// own choice instead. Below it, the rollouts' small differences are not trusted however
/// many there are: the Deep Seer incident's Oust on its own token led passing by 0.006.
/// Measured by `vellum_cli anchor-replay --guarded` over run-003's games of
/// `pimc18/omniscient/rollout/tuned@10M` (42 games, 2026-11-07), every decision it would
/// switch searched again from a fresh seed: at 0.02 the anchor switches 0.4 decisions a game
/// at a cost of 0.005 ± 0.001 a game by the search's own estimate; at 0.04, 0.7 for 0.013.
/// Measured before [`TURN_DISCOUNT`], which shrinks leads by a tenth to a quarter a few turns
/// out, so the margin now asks a little more.
pub const ANCHOR_MARGIN: f64 = 0.02;

/// The standard errors, across the trees, by which an anchored search's lead over greedy's
/// answer must clear zero.
pub const ANCHOR_ERRORS: f64 = 2.0;

/// The least share of the most visited candidate's visits that lets another be chosen by its
/// mean ([`Options::means`]): a mean resting on fewer visits is too noisy to overrule the vote.
const MEANS_FLOOR: u32 = 10;

/// The standard errors, across the trees, by which a candidate's lead in mean over the one
/// visited most must clear zero for [`Options::means`] to play it.
const MEANS_ERRORS: f64 = 2.0;

/// No node.
const NONE: u32 = u32::MAX;

/// How much less a game's result counts each turn it is put off: a search scores a win
/// `0.5 + 0.5 * TURN_DISCOUNT^t` and a loss `0.5 - 0.5 * TURN_DISCOUNT^t`, `t` the turns since
/// its tree's first root. Without it a decided position offers no best move, every move
/// winning (or losing) in nearly every rollout, and noise chose: in run-003, 45% of
/// `pimc18/omniscient/rollout/tuned@10M`'s searched decisions came
/// in positions it rated above 0.95 or below 0.05. So it now closes a won game out and drags
/// a lost one on. Measured by `vellum_cli agreement` over 60 of those positions and 60
/// contested ones (2026-11-07, two seeds each at 10M): the seeds chose alike in 60% of
/// decided positions undiscounted, 78% at 0.98 and 80% at 0.95, and in 78%, 77% and 90% of
/// contested ones. 0.98 rather than 0.95 because the stronger discount trades more of a
/// close game's chances for speed: at 0.95 a line winning 63% in 14 turns loses to one winning
/// 60% in 8.
pub const TURN_DISCOUNT: f64 = 0.98;

/// With [`Options::bonus`], the share of a game's score that [`TURN_DISCOUNT`] discounts; the
/// rest is who won. The whole discount moves a score by up to 0.5, so speed moves it by up to
/// 0.01. Without the option the whole score is discounted, and a loss on turn 13 scores 0.115
/// where one on turn 3 scores 0.029: stalling ten turns was worth more than a line that wins
/// one game in twenty, and when ahead, winning six turns sooner was worth risking five games in
/// a hundred. The `paired` test now keeps noise from choosing among moves in a decided
/// position, which was the reason for the full discount.
pub const SPEED_WEIGHT: f64 = 0.02;

/// The long-think searching agent.
#[derive(Debug)]
pub struct LongSearch<L: Layout = Small> {
    table: GameTable,
    /// The policy of the simulated games ([`Family::rollout_policy`]).
    policy: RolloutPolicy,
    /// The policy of the real decision ([`Family::root_policy`]), only where it differs
    /// from `policy`: read it through [`LongSearch::root`].
    root_policy: Option<RolloutPolicy>,
    expert: Option<ExpertAgent<L>>,
    combat_plan: combat::Plan<L>,
    settings: Settings,
    seed: u64,
    /// The next decision's index among the agent's own.
    decision: AgentDecision,
    kept: Option<Kept<L, Tree<L>>>,
    /// The proven win the agent is following ([`Options::prove`]), dropped where `kept` is.
    plan: Option<plan::Plan<L>>,
    /// The planning points of this turn where the prover found no win, and its steps so far.
    proving: plan::Proving,
    last: Option<Search>,
    /// A time limit on each decision, for an AI seat of an interactive game
    /// ([`LongSearch::with_deadline`]); none for a search that only its step budget ends.
    timing: Option<crate::stop::Timing>,
    /// For the adaptive opponent ([`LongSearch::adaptive`]), how it divides a turn's work and
    /// time among its decisions; none for a search that gives each decision its whole work.
    adaptive: Option<Adaptive>,
}

impl<L: Layout> LongSearch<L> {
    /// The policy that answers the real decision ([`Family::root_policy`]).
    fn root(&self) -> &RolloutPolicy {
        self.root_policy.as_ref().unwrap_or(&self.policy)
    }

    pub fn new(t: &GameTable, settings: Settings, seed: u64) -> Self {
        Self::resumed(t, settings, seed, AgentDecision(0))
    }

    /// The agent as it stands before its own decision `decision`, for a game resumed midway
    /// (as [`crate::Mcts::resumed`]).
    pub fn resumed(t: &GameTable, settings: Settings, seed: u64, decision: AgentDecision) -> Self {
        let family = settings.family;
        Self {
            table: t.clone(),
            policy: family.rollout_policy(t),
            root_policy: (family.options.fitroll || family.options.fitroot)
                .then(|| family.root_policy(t)),
            expert: family.options.expert.then(|| ExpertAgent::new(t, seed)),
            combat_plan: combat::Plan::default(),
            settings,
            seed,
            decision,
            kept: None,
            plan: None,
            proving: plan::Proving::default(),
            last: None,
            timing: None,
            adaptive: None,
        }
    }

    /// The same search under a time limit on each decision: it grows until its step budget
    /// runs out or the deadline passes, whichever comes first, and then plays the best
    /// candidate found so far. Each phase that has a share of the steps (the turn search's
    /// proposals, an anchored search's free rounds) gets the same share of the time. With
    /// less than one completed iteration or world for every candidate when the time is up,
    /// it plays the rollout policy's choice. A deadline makes the move depend on the
    /// machine's speed, so only interactive games give one.
    #[must_use]
    pub fn with_deadline(mut self, timing: crate::stop::Timing) -> Self {
        self.timing = Some(timing);
        self
    }

    /// The adaptive opponent ([`crate::ADAPTIVE`]): the same search, with the settings' work as
    /// the effort slider's `W`, dividing each turn's work and time among its decisions as
    /// [`adaptive`](self::adaptive) describes. Time limits count on `clock` from when each
    /// decision is asked; without one, it keeps the same allowances in steps alone, so that a
    /// seed reproduces its moves on any machine.
    #[must_use]
    pub fn adaptive(mut self, clock: Option<std::sync::Arc<dyn crate::stop::Clock>>) -> Self {
        self.adaptive = Some(Adaptive::new(clock));
        self
    }

    /// The shortcut rule at the real decision `d`: in one world dealt from what the agent sees,
    /// the rollout policy's shortcut rule ([`crate::shortcut::rule`]). A decision the agent only
    /// takes for another player (a controlled turn, CR 724) is not answered here.
    #[cold]
    #[inline(never)]
    fn shortcut_root(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
    ) -> Option<Choice> {
        if d.decider != d.player {
            return None;
        }
        let world = obs.determinize(&self.table, &mut decision.rng(self.seed));
        let answer = crate::shortcut::rule(&self.table, &world, d, &self.policy, true);
        // No search asked for these trials, so no search's budget pays for them.
        self.policy.forget_shortcut_work();
        answer
    }

    /// The trees for decision `d`, seeded from the agent's seed and the decision's index.
    fn plant(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
    ) -> Vec<Tree<L>> {
        let mut seeds = decision_seeds(self.seed, decision);
        let (n, resample) = match self.settings.family.method {
            Method::Pimc { worlds } => (worlds, false),
            Method::Ismcts { trees } => (trees, true),
            Method::Turn | Method::TurnBudget => (72, false),
        };
        let n = match self.settings.miniature {
            Some(m) if !resample => m.pimc_worlds,
            _ => n,
        };
        let known: Bitboard<L::Slot> = L::Slot::all().filter(|&slot| obs.knows(slot)).collect();
        (0..n.max(1))
            .map(|_| {
                Tree::new(
                    &self.table,
                    self.settings.family,
                    obs,
                    d,
                    known,
                    resample,
                    seeds.next_u64(),
                )
            })
            .collect()
    }

    /// The kept trees moved down to the chosen child, if `d` may reuse them: as
    /// [`crate::Mcts`]'s, no card changed zones and the player learned nothing since, and for
    /// a fixed world, it reached `d` straight from that child showing what the game shows.
    fn descend(
        &self,
        kept: Kept<L, Tree<L>>,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Option<(Vec<Tree<L>>, AgentDecision)> {
        kept.descend(obs, |tree, choice| {
            tree.descend(&self.table, choice, obs, d)
        })
    }

    /// Grows `trees` on decision `d` to the budget, in rounds, until the leader is settled.
    /// With the default answer `anchor`, the first [`FREE_ROUNDS`] grow as ever; then, if the
    /// leader differs from the default and `guards` holds, the rest of the work goes to the two
    /// alone, so that the choice between them is not made against a starved estimate.
    /// Returns the iterations run, the work they spent and the candidate checked against
    /// the default answer, if one was. With paired rollouts, the caller spends the reserved
    /// work outside the trees.
    fn grow(
        &self,
        trees: &mut [Tree<L>],
        anchor: Option<Choice>,
        guards: impl Fn(Choice) -> bool,
    ) -> (u64, u64, Option<Choice>) {
        self.grow_with(self.settings.work, trees, anchor, guards)
    }

    /// [`LongSearch::grow`] to `work` steps in all, counting the visits the trees hold as
    /// work already spent: how the adaptive opponent's escalated search continues its pilot's
    /// trees.
    fn grow_with(
        &self,
        work: u64,
        trees: &mut [Tree<L>],
        anchor: Option<Choice>,
        guards: impl Fn(Choice) -> bool,
    ) -> (u64, u64, Option<Choice>) {
        let n = trees.len() as u64;
        let shares: Vec<u64> = (0..n).map(|i| work / n + u64::from(i < work % n)).collect();
        // What each tree's kept visits are worth, at what its iterations have cost.
        let credit: Vec<u64> = trees
            .iter()
            .zip(&shares)
            .map(|(tree, &share)| (u64::from(tree.visits()) * tree.cost()).min(share))
            .collect();
        let start: Vec<(u64, u64)> = trees.iter().map(|t| (t.work, t.iterations)).collect();
        let plan = Plan {
            shares: &shares,
            credit: &credit,
            start: &start,
            threads: (self.settings.threads.max(1) as usize).min(trees.len()),
        };
        let mut checked = None;
        match anchor {
            None => self.rounds(trees, &plan, 1..=ROUNDS, Stop::Settled),
            Some(g) => {
                let g = usize::from(g.index());
                let cede = self.settings.family.options.cede;
                let stop = if cede { Stop::Ceded(g) } else { Stop::Settled };
                // The free rounds have their share of the steps, and so of a deadline's time.
                crate::stop::in_part(FREE_ROUNDS as u32, ROUNDS as u32, || {
                    self.rounds(trees, &plan, 1..=FREE_ROUNDS, stop);
                });
                let b = self.pick(trees);
                if b == g && cede {
                    // No challenger leads after the free rounds, so none gets the paired
                    // check, and the default is played whatever the last rounds find.
                } else if b == g || !guards(Choice::at(b)) {
                    if settled(trees, &plan, ROUNDS).is_none() {
                        self.rounds(trees, &plan, FREE_ROUNDS + 1..=ROUNDS, Stop::Settled);
                    }
                } else if self.settings.family.options.paired {
                    checked = Some(Choice::at(b));
                } else {
                    for tree in trees.iter_mut() {
                        tree.allowed = Some([b, g]);
                    }
                    self.rounds(trees, &plan, FREE_ROUNDS + 1..=ROUNDS, Stop::Never);
                    for tree in trees.iter_mut() {
                        tree.allowed = None;
                    }
                    checked = Some(Choice::at(b));
                }
            }
        }
        let (iterations, work) = trees
            .iter()
            .zip(&start)
            .fold((0, 0), |(i, w), (tree, &(w0, i0))| {
                (i + tree.iterations - i0, w + tree.work - w0)
            });
        (iterations, work, checked)
    }

    /// The root candidate the search would play before any anchor: the one visited most, or
    /// with [`Options::means`], the one [`by_means`] picks.
    fn pick(&self, trees: &[Tree<L>]) -> usize {
        if self.settings.family.options.means {
            by_means(&root_stats(trees))
        } else {
            let (visits, rewards) = totals(trees);
            leader(&visits, &rewards)
        }
    }

    /// For research: spend the whole budget comparing `a` with `b` at decision `d`, as an
    /// anchored search checks its own choice against the default. Unlike the lead
    /// a search reports for the candidate it visited most, it carries no bias from having
    /// been chosen. Keeps nothing.
    pub fn duel(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        a: Choice,
        b: Choice,
    ) -> AnchorCheck {
        if self.settings.family.options.paired {
            return self
                .paired_rollouts(obs, self.decision)
                .check([a, b], self.settings.work, self.settings.threads)
                .0;
        }
        let mut trees = self.plant(obs, d, self.decision);
        let n = trees.len() as u64;
        let work = self.settings.work;
        let shares: Vec<u64> = (0..n).map(|i| work / n + u64::from(i < work % n)).collect();
        let credit = vec![0; trees.len()];
        let start: Vec<(u64, u64)> = trees.iter().map(|t| (t.work, t.iterations)).collect();
        for tree in &mut trees {
            tree.allowed = Some([usize::from(a.index()), usize::from(b.index())]);
        }
        let plan = Plan {
            shares: &shares,
            credit: &credit,
            start: &start,
            threads: (self.settings.threads.max(1) as usize).min(trees.len()),
        };
        self.rounds(&mut trees, &plan, 1..=ROUNDS, Stop::Never);
        check(&trees, a, b)
    }

    /// Grows `trees` through `rounds` of `plan`, each to its share of the work so far, and
    /// no further once `stop` says so.
    fn rounds(
        &self,
        trees: &mut [Tree<L>],
        plan: &Plan<'_>,
        rounds: std::ops::RangeInclusive<u64>,
        stop: Stop,
    ) {
        let (table, policy) = (&self.table, &self.policy);
        let response = self.adaptive.as_ref().is_some_and(Adaptive::responding);
        for (tree, &share) in trees.iter_mut().zip(plan.shares) {
            // The last rollout in every tree can outlive a short response. Give each
            // tree its share from the start of this decision, so that an escalation
            // extends the pilot's limit without replenishing the steps it spent.
            tree.response_end = response.then(|| tree.begun.steps().saturating_add(share));
            // Other two-player searches keep playing their rollouts to completion.
            if !first_two(tree.state.players()) {
                tree.rollout_cap = share.max(ROLLOUT_FLOOR);
            }
        }
        for round in rounds {
            let targets: Vec<u64> = plan
                .shares
                .iter()
                .zip(plan.credit)
                .zip(plan.start)
                .map(|((&share, &credit), &(work, _))| {
                    (work + (share * round / ROUNDS)).saturating_sub(credit)
                })
                .collect();
            if plan.threads <= 1 {
                for (tree, &target) in trees.iter_mut().zip(&targets) {
                    tree.grow_to(table, policy, target);
                }
            } else {
                grow_parallel(table, policy, trees, &targets, plan.threads);
            }
            let done = match stop {
                Stop::Never => false,
                Stop::Settled => settled(trees, plan, ROUNDS).is_some(),
                Stop::Ceded(default) => {
                    settled(trees, plan, ROUNDS).is_some()
                        || settled(trees, plan, FREE_ROUNDS) == Some(default)
                }
            };
            if let Some(adaptive) = &self.adaptive {
                let (visits, rewards) = totals(trees);
                adaptive.round(leader(&visits, &rewards), done);
            }
            if round < ROUNDS && (done || crate::stop::ended()) {
                break;
            }
        }
    }
}

/// The same search in [`Large`], at the same place among its own decisions. The trees it kept
/// hold `Small` states, so they are dropped: its next search plants fresh ones.
impl Widen for LongSearch<Small> {
    type Large = LongSearch<Large>;

    fn widen(&self) -> LongSearch<Large> {
        LongSearch {
            table: self.table.clone(),
            policy: self.policy.clone(),
            root_policy: self.root_policy.clone(),
            expert: self.expert.as_ref().map(Widen::widen),
            combat_plan: self.combat_plan.widen(),
            settings: self.settings,
            seed: self.seed,
            decision: self.decision,
            kept: None,
            plan: None,
            proving: self.proving.widened(),
            last: None,
            timing: self.timing.clone(),
            adaptive: self.adaptive.as_ref().map(Adaptive::widened),
        }
    }
}

impl<L: Layout> Agent<L> for LongSearch<L> {
    /// The candidate visited most across the trees, of equals the best by mean; with
    /// [`Options::means`], [`by_means`]'s; with [`Options::anchor`], the guarded default
    /// answer unless it is clearly beaten. A decision with one
    /// candidate is never searched, nor is passing with one's own object on top of the stack,
    /// nor a pick that only orders cards bound for the bottom of a library
    /// ([`Prompt::orders_library_bottom`](vellum_engine::card::Prompt::orders_library_bottom)): its
    /// rollouts almost never reach those cards, so a search would spend seconds on noise.
    /// Asked a decision other than the one after its last (a game resumed, or taken back by an
    /// undo), it forgets its kept trees and combat plan and searches afresh.
    ///
    /// Under a time limit ([`LongSearch::with_deadline`]), the deadline starts as it is asked.
    fn choose(&mut self, obs: Observation<'_, L>, d: &Decision<L>, at: AgentDecision) -> Choice {
        if self.adaptive.is_some() {
            return self.choose_adaptive(obs, d, at);
        }
        match self.timing.as_ref().map(crate::stop::Timing::start) {
            Some(deadline) => {
                crate::stop::while_timed(Some(deadline), || self.choose_traced(obs, d, at, None))
            }
            None => self.choose_traced(obs, d, at, None),
        }
    }

    fn last_search(&self) -> Option<&Search> {
        self.last.as_ref()
    }

    fn prover_stats(&self) -> Option<ProverStats> {
        Some(LongSearch::prover_stats(self))
    }

    fn resume_point(&self) -> Option<AgentDecision> {
        let options = self.settings.family.options;
        if self.expert.is_some() || (options.anchor && options.combat) {
            // Match replay must rebuild the combat plan, the expert's included.
            return Some(AgentDecision(0));
        }
        Some(self.kept.as_ref().map_or(self.decision, Kept::chain))
    }
}
