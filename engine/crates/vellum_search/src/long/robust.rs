//! The plan check: whether the agent follows one of the plans the win prover found at a
//! planning point ([`Options::prove`](super::Options::prove)), or plays the search's own answer.
//!
//! The win prover answers every opponent's decision with a pass, so a plan it proves can lose
//! to a response the opponent really has: a counterspell on the plan's key spell, a discard
//! spell cast while the plan's key card waits in hand, or an attack in the turn a plan passes
//! after paying half its life for a pile. The check therefore replays each plan in worlds dealt
//! from the agent's observation ([`super::paired`]), with the opponent passing priority as the
//! prover assumed but attacking, blocking and making its other choices as the rollout policy
//! does, and then once more for each single response the opponent could make at each of its
//! priorities along the way. A land play can enable a response, including an activation of
//! the land itself, so the check also tries one response after a land play. A plan survives
//! a world when its replay wins and no response stops it.
//!
//! The plan that survives the most worlds is followed if it survives at least [`ADOPT`] of
//! them, over at least [`MIN_WORLDS`] worlds. Among ties keep the first proof unless
//! another wins on the same turn with more life to spare for an attack.
//! A check cut short by its budget leaves the agent with the search's answer.
//!
//! All the work is counted in engine steps, in the check's own `Scratch::counts`, so a seed
//! gives the same choice on any machine.

use vellum_engine::card::{AbilityKind, ObjectAbility};
use vellum_engine::profile::Limits;
use vellum_engine::sorting;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Outcome, Profile, Replay,
    Scratch, Seat, StallReason, State, Step, StepPosition, TurnStep, apply, next,
};

use super::plan::{PLAN_TURNS, Plan};
use super::{LongSearch, WORLD_STEPS};
use crate::AgentDecision;
use crate::prove::{Planned, passive};
use crate::rollout::RolloutPolicy;

/// How many plans the prover is asked for at a planning point.
pub(super) const PLANS: usize = 4;

/// How many worlds each plan is replayed in: enough for [`MIN_WORLDS`] with room for worlds
/// that run out of their layout's room, while a check of four plans with their responses
/// stays within the share of a decision's work it is given.
const WORLDS: u64 = 16;

/// The cap at one priority for land plays and, separately, other responses. For the latter, the
/// counterspells and discard that stop a plan rank high, and the many low-ranked activations a
/// board can offer would multiply the check's cost without changing what it finds.
const RESPONSES: usize = 8;

/// The fewest worlds a plan is adopted on. Fewer worlds say too little about the hidden cards
/// (a counterspell in one hand of four), and a check with no finished world says nothing.
const MIN_WORLDS: u32 = 8;

/// The share of the counted worlds a plan must survive to be adopted: a plan that fails in most
/// of the hands the opponent could hold is worse than the search's own answer.
const ADOPT: f64 = 0.5;

impl<L: Layout> LongSearch<L> {
    /// Which of `plans`, each proven from `d`, the agent follows, or none to play the search's
    /// own answer: each replayed in up to [`WORLDS`] worlds with every single response of the
    /// opponent's, within `budget` engine steps. When the best surviving plan passes the current
    /// turn without playing a land, also checks an otherwise identical line that plays a safe
    /// land before passing and prefers it when it survives at least as many worlds. Also records
    /// the steps spent and the worlds counted in [`ProverStats`](super::plan::ProverStats).
    pub(super) fn robust_plan(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
        mut plans: Vec<Plan<L>>,
        budget: u64,
    ) -> Option<Plan<L>> {
        let worlds = self.paired_rollouts(obs, decision);
        let start_turn = obs.turn().number();
        let mut check = Check {
            t: &self.table,
            policy: &self.policy,
            me: d.decider,
            start_turn,
            last_turn: 0,
            limit: budget,
            played_land_on_start: false,
            x: Scratch::unchecked(),
        };
        let mut survived = vec![0u32; plans.len()];
        let mut played_land = vec![false; plans.len()];
        let mut first_held = vec![None; plans.len()];
        let mut counted = 0u32;
        let mut counted_worlds = Vec::with_capacity(WORLDS as usize);
        let mut held = Vec::with_capacity(plans.len());
        // The deals are charged here, the copies and the engine's steps in `check.x`.
        let mut dealt = 0;
        for index in 0..WORLDS {
            if crate::stop::ended() || dealt + check.x.counts.decision_work() + WORLD_STEPS > budget
            {
                break;
            }
            dealt += WORLD_STEPS;
            check.limit = budget - dealt;
            let mut world = worlds.sample(index).world().clone();
            // A plan plays many more decisions in a turn than a search's profile allows.
            world.set_profile(Profile {
                limits: Limits::PLAYER,
                ..world.profile()
            });
            check.last_turn = world.turn().number().saturating_add(PLAN_TURNS);
            held.clear();
            let mut verdict = Verdict::Held;
            for (plan_ix, plan) in plans.iter().enumerate() {
                let mut state = world.clone();
                check.x.counts.copied();
                check.played_land_on_start = false;
                let v = check.play(&mut state, plan.clone(), d.clone(), Mode::Branching);
                if matches!(v, Verdict::Out | Verdict::Unknown) {
                    verdict = v;
                    break;
                }
                if check.played_land_on_start {
                    played_land[plan_ix] = true;
                }
                held.push(v == Verdict::Held);
            }
            match verdict {
                Verdict::Out => break,
                // A world that ran out of its layout's room shows nothing about the plans.
                Verdict::Unknown => continue,
                Verdict::Held | Verdict::Failed => {}
            }
            let world_ix = counted_worlds.len();
            counted_worlds.push(world);
            counted += 1;
            for ((total, first), &h) in survived.iter_mut().zip(first_held.iter_mut()).zip(&held) {
                if h {
                    *total += 1;
                    first.get_or_insert(world_ix);
                }
            }
        }
        let best = pick_best(&plans, &survived, &played_land);
        let adopted = if counted >= MIN_WORLDS
            && let Some(i) = best
        {
            let adopt_min = (ADOPT * f64::from(counted)).ceil() as u32;
            let upgraded = if !played_land[i] && !counted_worlds.is_empty() {
                let seed_world = first_held[i].unwrap_or(0);
                check.limit = budget.saturating_sub(dealt);
                check.with_safe_land(
                    obs,
                    d,
                    &plans[i],
                    &counted_worlds,
                    seed_world,
                    survived[i].max(adopt_min),
                )
            } else {
                None
            };
            upgraded.or_else(|| {
                (f64::from(survived[i]) >= ADOPT * f64::from(counted)).then(|| plans.swap_remove(i))
            })
        } else {
            None
        };
        let spent = dealt + check.x.counts.decision_work();
        self.proving.stats.check_steps += spent;
        self.proving.stats.worlds += u64::from(counted);
        adopted
    }
}

/// Prefer the plan that survived the most worlds, then the safer win on the same turn, then a
/// plan with the same win that already plays a land on the current turn, then the first proof.
fn pick_best<L: Layout>(
    plans: &[Plan<L>],
    survived: &[u32],
    played_land: &[bool],
) -> Option<usize> {
    (0..plans.len()).reduce(|best, i| {
        if survived[i] > survived[best]
            || (survived[i] == survived[best]
                && (plans[i].win.safer_than(plans[best].win)
                    || (plans[i].win == plans[best].win && played_land[i] && !played_land[best])))
        {
            i
        } else {
            best
        }
    })
}

/// The state and remaining plan at the last main-phase pass on `start_turn` where a land play
/// is legal.
struct PassPoint<L: Layout> {
    insert_at: usize,
    state: State<L>,
    decision: Decision<L>,
    suffix: Plan<L>,
}

/// One plan check's game: the table, the agent's seat, and the turn and steps it may reach.
struct Check<'a, L: Layout> {
    t: &'a GameTable,
    /// The rollout policy, which ranks the opponent's responses and makes their choices.
    policy: &'a RolloutPolicy,
    me: Seat,
    /// The turn the planning point began on.
    start_turn: u16,
    /// The last turn a replay may reach before it wins.
    last_turn: u16,
    /// The steps `x` may count before the check stops.
    limit: u64,
    /// Whether the main line of the current replay played a land on `start_turn`.
    played_land_on_start: bool,
    x: Scratch<L>,
}

/// How a replay of a plan ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verdict {
    /// The agent won, and no response tried stopped it.
    Held,
    /// The game ended otherwise, ran past the plan's turns, or left the plan without an
    /// answer, on the replay or after a response.
    Failed,
    /// The world ran out of its layout's room: the world shows nothing.
    Unknown,
    /// The check's budget ran out.
    Out,
}

/// How the opponent plays at its priority in a replay. Its other decisions (attacks, blocks,
/// targets, the choices of the response it made) are the rollout policy's in every mode.
#[derive(Clone, Copy)]
enum Mode<'a, L: Layout> {
    /// Passes, and at each priority each of its responses is tried in a branch.
    Branching,
    /// The opponent played a land. Try spells and activations, but no more land plays.
    AfterLand,
    /// The opponent made a response at this stack depth. Pass the extra priority
    /// windows it opens without consuming answers planned for after it.
    Responding {
        step: StepPosition,
        stack: &'a [vellum_engine::state::StackEntry<L>],
        passes: u8,
    },
    /// Passes: the branch's one response is made.
    Passive,
}

impl<L: Layout> Mode<'_, L> {
    // A response such as cycling opens priority while it is on the stack. When
    // it resolves, players who passed before the response get priority again.
    // Neither window should consume the proof's next answer. Some windows pass
    // automatically, so we may already be at the next step or down the stack.
    fn extra_priority(&mut self, s: &State<L>, d: &Decision<L>) -> bool {
        let Self::Responding {
            step,
            stack,
            passes,
        } = *self
        else {
            return false;
        };
        // A spell may already have resolved and its trigger taken its place.
        // That is a new priority, even if the stack has the same depth.
        if s.step_position() != step || !s.stack().starts_with(stack) {
            *self = Self::Passive;
        } else if d.kind == DecisionKind::Priority {
            if s.stack().len() > stack.len() || s.turn().passes() < passes {
                return true;
            }
            *self = Self::Passive;
        }
        false
    }
}

impl<L: Layout> Check<'_, L> {
    /// Plays `plan` on from `d` in `s` to the end of the game or the plan, in `mode`.
    fn play(
        &mut self,
        s: &mut State<L>,
        mut plan: Plan<L>,
        d: Decision<L>,
        mut mode: Mode<'_, L>,
    ) -> Verdict {
        let mut d = d;
        loop {
            if self.x.counts.decision_work() >= self.limit {
                return Verdict::Out;
            }
            let c = if mode.extra_priority(s, &d) {
                passive(&d)
            } else if d.decider == self.me {
                if d.len() < 2 {
                    Choice(0)
                } else if off_plan(d.kind) {
                    self.policy.choose(self.t, Observation::new(s, self.me), &d)
                } else if d.player != self.me {
                    // Another player's decision the agent makes for them is not on the plan.
                    return Verdict::Failed;
                } else {
                    match plan.follow(Observation::new(s, self.me), &d) {
                        Some(c) => {
                            if matches!(mode, Mode::Branching)
                                && s.turn().number() == self.start_turn
                                && matches!(
                                    d.candidates.option(c),
                                    Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
                                )
                            {
                                self.played_land_on_start = true;
                            }
                            c
                        }
                        None => return Verdict::Failed,
                    }
                }
            } else {
                if matches!(mode, Mode::Branching | Mode::AfterLand)
                    && d.kind == DecisionKind::Priority
                {
                    match self.responses(s, &plan, &d, mode) {
                        Verdict::Held => {}
                        v => return v,
                    }
                }
                if d.kind == DecisionKind::Priority {
                    passive(&d)
                } else {
                    self.policy
                        .choose(self.t, Observation::new(s, d.decider), &d)
                }
            };
            apply(s, self.t, &mut self.x, &mut Replay, c);
            let step = next(s, self.t, &mut self.x, &mut Replay);
            // Nobody reads the copy's events.
            self.x.events.drain_tagged().for_each(drop);
            if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
                return Verdict::Unknown;
            }
            d = match step {
                Step::Over(Outcome::Win(winner)) if s.team(self.me).contains(winner) => {
                    return Verdict::Held;
                }
                Step::Over(_) => return Verdict::Failed,
                Step::Decide(next) => next,
            };
            if s.turn().number() > self.last_turn {
                return Verdict::Failed;
            }
        }
    }

    /// Each response of the opponent at `d`, their priority in `s`, tried in a branch that
    /// plays `plan` on: [`Verdict::Held`] if no response stops it.
    fn responses(
        &mut self,
        s: &State<L>,
        plan: &Plan<L>,
        d: &Decision<L>,
        mode: Mode<'_, L>,
    ) -> Verdict {
        let scores = self
            .policy
            .scores(self.t, Observation::new(s, d.decider), d);
        let mut tried: Vec<Choice> = (0..d.len())
            .map(Choice::at)
            .filter(|&c| self.is_response(s, d, c))
            .collect();
        // The rollout policy's order, the first candidate among equals.
        sorting::by_key(&mut tried, |&c| {
            std::cmp::Reverse(scores.get(usize::from(c.index())).copied().flatten())
        });
        tried.truncate(RESPONSES);
        // Land plays have their own allowance so they never displace a direct response.
        if matches!(mode, Mode::Branching) {
            tried.extend(
                (0..d.len())
                    .map(Choice::at)
                    .filter(|&c| {
                        matches!(
                            d.candidates.option(c),
                            Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
                        )
                    })
                    .take(RESPONSES),
            );
        }
        for c in tried {
            let after = if matches!(
                d.candidates.option(c),
                Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
            ) {
                Mode::AfterLand
            } else {
                Mode::Responding {
                    step: s.step_position(),
                    stack: s.stack(),
                    passes: s.turn().passes(),
                }
            };
            let mut branch = s.clone();
            self.x.counts.copied();
            let verdict = self.respond(&mut branch, plan.clone(), c, after);
            if verdict != Verdict::Held {
                return verdict;
            }
        }
        Verdict::Held
    }

    /// Applies the response `c` in `s`, at the opponent's priority, and plays `plan` on after
    /// it.
    fn respond(
        &mut self,
        s: &mut State<L>,
        plan: Plan<L>,
        c: Choice,
        mode: Mode<'_, L>,
    ) -> Verdict {
        if self.x.counts.decision_work() >= self.limit {
            return Verdict::Out;
        }
        apply(s, self.t, &mut self.x, &mut Replay, c);
        let step = next(s, self.t, &mut self.x, &mut Replay);
        self.x.events.drain_tagged().for_each(drop);
        if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
            return Verdict::Unknown;
        }
        let next = match step {
            Step::Over(Outcome::Win(winner)) if s.team(self.me).contains(winner) => {
                return Verdict::Held;
            }
            Step::Over(_) => return Verdict::Failed,
            Step::Decide(next) => next,
        };
        self.play(s, plan, next, mode)
    }

    /// If `plan` passes `start_turn` without playing a land while a safe land play is legal
    /// before its last main-phase pass on `start_turn`, builds that variant and verifies the
    /// complete line against every world in `worlds` (including opponent responses). Returns
    /// the variant only when it finishes every world within budget and survives at least
    /// `min_survived` of them.
    fn with_safe_land(
        &mut self,
        obs: Observation<'_, L>,
        root_d: &Decision<L>,
        plan: &Plan<L>,
        worlds: &[State<L>],
        seed_world: usize,
        min_survived: u32,
    ) -> Option<Plan<L>> {
        let pass = self.last_pass_with_land(&worlds[seed_world], root_d, plan)?;
        let scores = self.policy.scores(
            self.t,
            Observation::new(&pass.state, self.me),
            &pass.decision,
        );
        let mut lands: Vec<Choice> = (0..pass.decision.len())
            .map(Choice::at)
            .filter(|&c| {
                matches!(
                    pass.decision.candidates.option(c),
                    Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
                ) && scores
                    .get(usize::from(c.index()))
                    .copied()
                    .flatten()
                    .is_some_and(|score| score > 0)
            })
            .collect();
        sorting::by_key(&mut lands, |&c| {
            std::cmp::Reverse(scores.get(usize::from(c.index())).copied().flatten())
        });
        for land in lands {
            if crate::stop::ended() || self.x.counts.decision_work() >= self.limit {
                return None;
            }
            let Some(candidate) = self.build_land_candidate(obs, plan, &pass, land) else {
                continue;
            };
            if self.verify_candidate(&candidate, root_d, worlds, min_survived) {
                return Some(candidate);
            }
        }
        None
    }

    /// Replays `pass.suffix` passively after playing `land` at `pass.state`, recording any
    /// extra passes over our own stack or empty stack opened by the new land (such as holding
    /// an untapped fetch land through the opponent's turn). Returns the complete candidate
    /// plan if it still wins on schedule without disrupting entry choices or triggers.
    fn build_land_candidate(
        &mut self,
        obs: Observation<'_, L>,
        plan: &Plan<L>,
        pass: &PassPoint<L>,
        land: Choice,
    ) -> Option<Plan<L>> {
        // Only splice a land whose entry returns directly to priority in the same main
        // phase with an empty stack, so an entry choice or trigger (such as surveil into
        // a prepared library) cannot break the rest of the plan.
        let mut probe = pass.state.clone();
        self.x.counts.copied();
        apply(&mut probe, self.t, &mut self.x, &mut Replay, land);
        let step = next(&mut probe, self.t, &mut self.x, &mut Replay);
        self.x.events.drain_tagged().for_each(drop);
        let Step::Decide(mut d) = step else {
            return None;
        };
        if d.decider != self.me
            || d.player != self.me
            || d.kind != DecisionKind::Priority
            || !probe.stack().is_empty()
            || probe.step_position() != pass.state.step_position()
        {
            return None;
        }
        let land_step = Planned::of(&pass.state, &pass.decision, land);
        let mut new_tail = vec![land_step.clone()];
        let mut suffix = pass.suffix.clone();
        let last_turn = self.start_turn.saturating_add(PLAN_TURNS);
        loop {
            if crate::stop::ended() || self.x.counts.decision_work() >= self.limit {
                return None;
            }
            let c = if d.decider == self.me {
                if d.len() < 2 {
                    Choice(0)
                } else if off_plan(d.kind) {
                    self.policy
                        .choose(self.t, Observation::new(&probe, self.me), &d)
                } else if d.player != self.me {
                    return None;
                } else {
                    let before_len = suffix.remaining();
                    let next_planned = suffix.peek().cloned();
                    if let Some(c) = suffix.follow(Observation::new(&probe, self.me), &d) {
                        if suffix.remaining() < before_len
                            && let Some(planned) = next_planned
                        {
                            new_tail.push(planned);
                        } else {
                            new_tail.push(Planned::of(&probe, &d, c));
                        }
                        c
                    } else if d.kind == DecisionKind::Priority
                        && probe.stack().iter().all(|e| e.controller() == self.me)
                        && let Some(pass) = (0..d.len())
                            .map(Choice::at)
                            .find(|&c| d.candidates.option(c) == Some(Opt::Pass))
                    {
                        new_tail.push(Planned::of(&probe, &d, pass));
                        pass
                    } else {
                        return None;
                    }
                }
            } else if d.kind == DecisionKind::Priority {
                passive(&d)
            } else {
                self.policy
                    .choose(self.t, Observation::new(&probe, d.decider), &d)
            };
            apply(&mut probe, self.t, &mut self.x, &mut Replay, c);
            let step = next(&mut probe, self.t, &mut self.x, &mut Replay);
            self.x.events.drain_tagged().for_each(drop);
            if probe.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
                return None;
            }
            d = match step {
                Step::Over(Outcome::Win(winner)) if probe.team(self.me).contains(winner) => {
                    let mut candidate = plan.clone();
                    candidate.replace_suffix(pass.insert_at, new_tail, &land_step, obs);
                    return Some(candidate);
                }
                Step::Over(_) => return None,
                Step::Decide(next) => next,
            };
            if probe.turn().number() > last_turn {
                return None;
            }
        }
    }

    /// Replays `plan` passively on `world` to find the last main-phase pass on `start_turn`
    /// where a land play is legal, if `plan` passes `start_turn` without playing a land.
    fn last_pass_with_land(
        &mut self,
        world: &State<L>,
        root_d: &Decision<L>,
        plan: &Plan<L>,
    ) -> Option<PassPoint<L>> {
        let mut s = world.clone();
        self.x.counts.copied();
        let mut sim = plan.clone();
        let mut d = root_d.clone();
        let last_turn = world.turn().number().saturating_add(PLAN_TURNS);
        let mut passed_start_turn = false;
        let mut last_pass = None;
        loop {
            if crate::stop::ended() || self.x.counts.decision_work() >= self.limit {
                return None;
            }
            if s.turn().number() > self.start_turn {
                passed_start_turn = true;
            }
            let c = if d.decider == self.me {
                if d.len() < 2 {
                    Choice(0)
                } else if off_plan(d.kind) {
                    self.policy
                        .choose(self.t, Observation::new(&s, self.me), &d)
                } else if d.player != self.me {
                    return None;
                } else {
                    let remaining = sim.remaining();
                    let before = sim.clone();
                    let c = sim.follow(Observation::new(&s, self.me), &d)?;
                    if s.turn().number() == self.start_turn {
                        if matches!(
                            d.candidates.option(c),
                            Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
                        ) {
                            return None;
                        }
                        if d.kind == DecisionKind::Priority
                            && s.turn().active() == self.me
                            && matches!(
                                s.turn().step(),
                                TurnStep::PrecombatMain | TurnStep::PostcombatMain
                            )
                            && s.stack().is_empty()
                            && d.candidates.option(c) == Some(Opt::Pass)
                            && (0..d.len()).any(|i| {
                                matches!(
                                    d.candidates.option(Choice::at(i)),
                                    Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
                                )
                            })
                        {
                            self.x.counts.copied();
                            last_pass = Some(PassPoint {
                                insert_at: remaining,
                                state: s.clone(),
                                decision: d.clone(),
                                suffix: before,
                            });
                        }
                    }
                    c
                }
            } else if d.kind == DecisionKind::Priority {
                passive(&d)
            } else {
                self.policy
                    .choose(self.t, Observation::new(&s, d.decider), &d)
            };
            apply(&mut s, self.t, &mut self.x, &mut Replay, c);
            let step = next(&mut s, self.t, &mut self.x, &mut Replay);
            self.x.events.drain_tagged().for_each(drop);
            if s.outcome() == Some(Outcome::Stalled(StallReason::Capacity)) {
                return None;
            }
            d = match step {
                Step::Over(Outcome::Win(winner)) if s.team(self.me).contains(winner) => {
                    return passed_start_turn.then_some(last_pass).flatten();
                }
                Step::Over(_) => return None,
                Step::Decide(next) => next,
            };
            if s.turn().number() > last_turn {
                return None;
            }
        }
    }

    /// Whether `candidate` survives at least `min_survived` of `worlds` under full opponent
    /// response checking, stopping early if it can no longer reach `min_survived`.
    fn verify_candidate(
        &mut self,
        candidate: &Plan<L>,
        root_d: &Decision<L>,
        worlds: &[State<L>],
        min_survived: u32,
    ) -> bool {
        let total = worlds.len() as u32;
        let mut survived = 0u32;
        for (ix, world) in worlds.iter().enumerate() {
            if crate::stop::ended() || self.x.counts.decision_work() >= self.limit {
                return false;
            }
            let mut state = world.clone();
            self.x.counts.copied();
            self.last_turn = state.turn().number().saturating_add(PLAN_TURNS);
            match self.play(
                &mut state,
                candidate.clone(),
                root_d.clone(),
                Mode::Branching,
            ) {
                Verdict::Held => survived += 1,
                Verdict::Failed => {}
                Verdict::Out | Verdict::Unknown => return false,
            }
            let remaining = total - (ix as u32 + 1);
            if survived + remaining < min_survived {
                return false;
            }
        }
        survived >= min_survived
    }

    /// Whether candidate `c` of `d` is a response the check tries: a cast, or an activation
    /// of an ability that is not a mana ability.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face up of the permanent whose ability is activated"
    )]
    fn is_response(&self, s: &State<L>, d: &Decision<L>, c: Choice) -> bool {
        match d.candidates.option(c) {
            Some(Opt::Cast { .. }) => true,
            Some(Opt::Activate { slot, ability }) => {
                let ObjectAbility::Own(i) = ability else {
                    return true;
                };
                let card = s.definition(slot).record(self.t).0;
                let face = self.t.def(card).face(s.object(slot).face());
                face.abilities
                    .get(i.index())
                    .is_none_or(|a| a.kind() != AbilityKind::Mana)
            }
            _ => false,
        }
    }
}

/// Whether a decision of `kind` is one the agent makes without its plan, which goes on after
/// it: the declaration of blockers and what each blocks. The prover's opponents never attack,
/// so no plan holds an answer to them, and an attack the agent survives leaves the plan as good
/// as before it.
fn off_plan(kind: DecisionKind) -> bool {
    matches!(kind, DecisionKind::Blocker | DecisionKind::BlockTarget)
}

/// The answer to `d` of the plan in `live`, while it is live: at `me`'s own decisions with a
/// choice in the real game ([`LongSearch::follow_plan`]), except the blocks the search makes
/// ([`off_plan`]). The plan is dropped once a decision's candidates do not have its next
/// answer, and once its last answer is given.
pub(super) fn follow_live<L: Layout>(
    live: &mut Option<Plan<L>>,
    me: vellum_engine::Seat,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<Choice> {
    if d.decider != me || d.len() < 2 || off_plan(d.kind) {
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
