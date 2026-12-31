//! A proven win the agent is following ([`Options::prove`](super::Options::prove)): the line
//! of its own answers that the win prover ([`crate::prove`]) found at a planning point, played
//! one answer at a time while each is among the candidates of the agent's next decision, and
//! that decision looks like the one the answer was planned at ([`Planned::fits`]).
//!
//! The prover searched a world dealt from the agent's observation, in which every card the
//! agent did not know was dealt at random into its slot. A slot the agent did not know when it
//! planned (a library card, say) can hold another card in the real game, and so can a library
//! slot after a shuffle, which deals the library's cards anew among its slots in each world
//! differently. So an answer naming such a slot is followed by the card the slot held in the
//! proving world when the line gave the answer ([`Planned::card`]): the first candidate naming
//! a card the agent now knows to be that card. That slot and card are then the real slot found
//! for the rest of the plan, so a pile picked by card is put in order by the same cards.

use crate::bounded::Quantity as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use vellum_engine::sorting;

use serde::{Deserialize, Serialize};

use vellum_engine::state::Pending;
use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, Layout, Observation, Opt, Scratch, Seat, SlotId,
    State, TurnStep, Zone, interchangeable,
};

use super::{LongSearch, names_slot, with_slot};
use crate::AgentDecision;
use crate::prove::threat::{self, ThreatSettings};
use crate::prove::{Answer, LETHAL_WATCH, Planned, Proof, ProveSettings, Prover, find};

/// The rest of a proven line, and how its slots map to the real game's.
#[derive(Clone, Debug)]
pub(super) struct Plan<L: Layout> {
    pub(super) win: crate::prove::Win,
    /// The answers still to give, the next one last.
    rest: Vec<Planned<L>>,
    /// The real slot of each slot of the proving world the line names, with the card it held
    /// when the line named it ([`Planned::card`]). A slot the agent knew to hold that card
    /// outside a library when it planned is its own real slot; any other is found by card at
    /// the first answer that names it ([`Plan::by_card`]).
    found: Vec<(Named<L>, L::Slot)>,
}

/// A slot of the proving world and the card it held when the line named it, as the index of
/// its definition ([`vellum_engine::definition::Definition::key`]).
type Named<L> = (<L as Layout>::Slot, usize);

impl<L: Layout> Plan<L> {
    /// The plan of `proof`, proven in a world dealt from `obs`. Its first answer is to the
    /// decision the proof was asked from.
    pub(super) fn new(proof: Proof<L>, obs: Observation<'_, L>) -> Self {
        let mut found = Vec::new();
        for planned in &proof.line {
            if let (Some(slot), Some(card)) = (planned.answer.slot(), planned.card)
                && obs.knows(slot)
                && obs.object(slot).zone() != Zone::Library
                && obs.shown().definition(slot).key().index() == card
                && !found.contains(&((slot, card), slot))
            {
                found.push(((slot, card), slot));
            }
        }
        let mut rest = proof.line;
        rest.reverse();
        Self {
            rest,
            found,
            win: proof.win,
        }
    }

    /// Whether every answer has been given.
    pub(super) fn is_done(&self) -> bool {
        self.rest.is_empty()
    }

    /// How many answers remain in the plan.
    pub(super) fn remaining(&self) -> usize {
        self.rest.len()
    }

    /// The next planned answer without consuming it.
    pub(super) fn peek(&self) -> Option<&Planned<L>> {
        self.rest.last()
    }

    /// Replaces the last `suffix_len` answers of the plan with `new_tail` (in execution order),
    /// recording `land_step`'s real slot when it was already known outside a library in `obs`.
    pub(super) fn replace_suffix(
        &mut self,
        suffix_len: usize,
        mut new_tail: Vec<Planned<L>>,
        land_step: &Planned<L>,
        obs: Observation<'_, L>,
    ) {
        if let (Some(slot), Some(card)) = (land_step.answer.slot(), land_step.card)
            && obs.knows(slot)
            && obs.object(slot).zone() != Zone::Library
            && obs.shown().definition(slot).key().index() == card
            && !self.found.contains(&((slot, card), slot))
        {
            self.found.push(((slot, card), slot));
        }
        new_tail.reverse();
        new_tail.extend_from_slice(&self.rest[suffix_len..]);
        self.rest = new_tail;
    }

    /// The candidate of `d` that the plan's next answer names, which it then gives up, or
    /// none if `d` does not look like the decision the answer was planned at
    /// ([`Planned::fits`]) or no candidate is that answer.
    pub(super) fn follow(&mut self, obs: Observation<'_, L>, d: &Decision<L>) -> Option<Choice> {
        // Losing a mana source can leave no legal response. Skip passes
        // the engine made automatically once their step or stack entry has
        // passed. During a choice in resolution the committed stack still
        // includes the resolving entry, but priority on it has already ended.
        let step = obs.shown().step_position();
        let resolving = matches!(obs.shown().pending(), Pending::Resolving(_));
        let depth = obs.stack().len().saturating_sub(usize::from(resolving));
        while self.rest.last().is_some_and(|p| {
            p.kind == DecisionKind::Priority
                && p.answer == Answer::Option(Opt::Pass)
                && (p.step < step || (p.step == step && p.depth > depth))
        }) {
            self.rest.pop();
        }
        let next = self.rest.last()?;
        // An attack or spell can give us priority before the planned draw.
        // Keep waiting if we can only activate abilities reserved for later.
        // A counterspell or other new response still gets the usual search.
        if d.kind == DecisionKind::Priority
            && obs.turn().active() != d.decider
            && (obs.turn().number(), obs.turn().step()) < next.when
            && d.candidates.options().all(|o| {
                o == Opt::Pass
                    || matches!(o, Opt::Activate { .. })
                        && self.rest.iter().any(|p| p.answer == Answer::Option(o))
            })
        {
            return Some(crate::prove::passive(d));
        }
        if !next.fits(obs.stack(), d) {
            return None;
        }
        let mut real = None;
        if let Some(key) = next.answer.slot().zip(next.card) {
            let Some(&(_, slot)) = self.found.iter().find(|&&(k, _)| k == key) else {
                let (c, slot) = self.by_card(obs, d, &next.answer, key.1)?;
                self.found.push((key, slot));
                self.rest.pop();
                return Some(c);
            };
            real = Some((key, slot));
        }
        let answer = real.map_or_else(
            || next.answer.clone(),
            |(_, slot)| retarget(&next.answer, slot),
        );
        let choice = if let Some(c) = find(d, &answer) {
            c
        } else {
            let (c, other) = alike(obs, d, &answer, &self.found)?;
            // The copy given stands for the one the line named, and that one for it.
            if let Some((key, real)) = real {
                for (_, r) in &mut self.found {
                    if *r == other {
                        *r = real;
                    } else if *r == real {
                        *r = other;
                    }
                }
                debug_assert!(self.found.contains(&(key, other)));
            }
            c
        };
        self.rest.pop();
        Some(choice)
    }

    /// The first candidate of `d` that is `planned` with its slot replaced by one the agent
    /// knows to hold the definition `card`, with that slot. The slot is not one the plan
    /// already found for another answer, nor one it names directly: a pile picked by card
    /// from the library must leave the copy in the graveyard that the line picks next.
    fn by_card(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        planned: &Answer<L>,
        card: usize,
    ) -> Option<(Choice, L::Slot)> {
        (0..d.len()).find_map(|i| {
            let c = Choice::at(i);
            let slot = candidate_slot(d, c)?;
            let fits = obs.knows(slot)
                && obs.shown().definition(slot).key().index() == card
                && !self.found.iter().any(|&(_, real)| real == slot)
                && find(d, &retarget(planned, slot)) == Some(c);
            fits.then_some((c, slot))
        })
    }
}

/// The slot candidate `c` of `d` names, if any.
fn candidate_slot<L: Layout>(d: &Decision<L>, c: Choice) -> Option<L::Slot> {
    match d.candidates {
        Candidates::Objects(_) => d.candidates.object(c),
        _ => d.candidates.option(c).and_then(names_slot),
    }
}

/// The candidate of `d` that is `answer` with its slot replaced by one interchangeable with it
/// ([`interchangeable`]), with that slot. Of interchangeable cards the engine offers one, the
/// first, which need not be the copy the line named: three Street Wraiths of a pile, one
/// picked from the graveyard and two from the library, are one candidate when the pile is put
/// in order. When the last copies are all alike the engine orders them without
/// asking. A different copy can then be in hand, with the one we expected still
/// in the library. Swap the mappings of those two known copies too.
fn alike<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    answer: &Answer<L>,
    found: &[(Named<L>, L::Slot)],
) -> Option<(Choice, L::Slot)> {
    let slot = answer.slot()?;
    (0..d.len()).find_map(|i| {
        let c = Choice::at(i);
        let other = candidate_slot(d, c)?;
        let fits = other != slot
            && (interchangeable(obs.shown(), slot, other)
                || (obs.object(slot).zone() == Zone::Library
                    && obs.object(other).zone() == Zone::Hand
                    && obs.object(slot).owner() == obs.object(other).owner()
                    && obs.card(slot).is_some()
                    && obs.card(slot) == obs.card(other)
                    && found.iter().any(|&(_, real)| real == other)))
            && find(d, &retarget(answer, other)) == Some(c);
        fits.then_some((c, other))
    })
}

/// `answer` naming `to` in place of its slot.
fn retarget<L: Layout>(answer: &Answer<L>, to: L::Slot) -> Answer<L> {
    match *answer {
        Answer::Object(_) => Answer::Object(to),
        Answer::Option(option) => Answer::Option(with_slot(option, to)),
        Answer::Index(c) => Answer::Index(c),
    }
}

/// The share of a decision's work spent at a planning point: an eighth where the table holds a
/// way to win other than damage, a thirty-second where only an opponent's low life makes a win
/// by damage worth looking for. The prover may spend half of it, and the plan check that
/// chooses among its plans ([`super::robust`]) the rest.
pub(super) const PROVE_SHARE: u64 = 8;
const LETHAL_SHARE: u64 = 32;

/// The prover's settings at a planning point: through the agent's next turn in a two-player
/// game, in at most 40 of its own decisions.
pub(super) const PLAN_TURNS: u16 = 2;
const PLAN_DEPTH: u16 = 40;

/// The threat check's share of a decision's work: a sixteenth, for all its worlds and answers.
const THREAT_SHARE: u64 = 16;

/// The threat check deals four worlds, needs a win proven in two of them before it looks for an
/// answer, and tries at most eight answers, in the root policy's order.
const THREAT: ThreatSettings = ThreatSettings {
    worlds: 4,
    proven: 2,
    answers: 8,
    prove: ProveSettings {
        turns: PLAN_TURNS,
        steps: 0,
        max_depth: PLAN_DEPTH,
    },
};

/// Mixed into the agent's seed for the threat check's worlds, so that they are not the world
/// [`LongSearch::shortcut_root`] dealt at the same decision.
const THREAT_SALT: u64 = 0x7468_7265_6174;

/// What the agent remembers of its prover: the planning points of the current turn where it
/// found no win, so that it does not spend the same steps again when nothing of its own has
/// changed, and the steps it has spent in the whole game.
#[derive(Debug, Default)]
pub(super) struct Proving {
    /// The turn the failures are from.
    turn: u16,
    /// Each failed planning point's key ([`resources`]) and the most steps it was given.
    failed: Vec<(u64, u64)>,
    /// The prover's steps in the game so far.
    spent: u64,
    /// The other counts the ladder reports ([`ProverStats`]); its `steps` is `spent`.
    pub(super) stats: ProverStats,
}

/// What an agent's prover did in a game, in counts that depend on the seed alone (engine steps
/// and events, never time), for the ladder's records and report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProverStats {
    /// Planning points where the prover ran: not those skipped because an equal one had
    /// already failed this turn.
    pub attempts: u64,
    /// The attempts that found at least one proof.
    pub proofs: u64,
    /// Plans the plan check chose and the agent began to follow.
    pub adopted: u64,
    /// Adopted plans whose last answer was given.
    pub completed: u64,
    /// The engine steps the prover and the threat check spent.
    pub steps: u64,
    /// The engine steps the plan check spent, deals of its worlds included.
    pub check_steps: u64,
    /// The worlds the plan check counted a verdict in, summed over its checks.
    pub worlds: u64,
}

impl ProverStats {
    /// The sum of two games' counts.
    #[must_use]
    pub fn plus(self, o: ProverStats) -> ProverStats {
        ProverStats {
            attempts: self.attempts + o.attempts,
            proofs: self.proofs + o.proofs,
            adopted: self.adopted + o.adopted,
            completed: self.completed + o.completed,
            steps: self.steps + o.steps,
            check_steps: self.check_steps + o.check_steps,
            worlds: self.worlds + o.worlds,
        }
    }
}

impl Proving {
    /// The same record for the agent in [`vellum_engine::Large`], whose slots key differently:
    /// only the steps spent carry over.
    pub(super) fn widened(&self) -> Self {
        Self {
            spent: self.spent,
            stats: self.stats,
            ..Self::default()
        }
    }

    /// Whether a planning point keyed `key` on turn `turn` already failed with at least
    /// `steps`. A new turn forgets the failures of the last.
    fn failed(&mut self, turn: u16, key: u64, steps: u64) -> bool {
        if turn != self.turn {
            self.turn = turn;
            self.failed.clear();
        }
        (self.failed.iter()).any(|&(k, given)| k == key && given >= steps)
    }
}

/// The key of the agent's own resources at a planning point: the turn and its step, the
/// agent's life, mana and lands played, and each card it holds in hand, controls on the
/// battlefield, owns in its graveyard or knows in its library, with its status (tapped,
/// counters and the rest). An opponent's cards are left out: the prover answers every
/// opponent decision with a pass, so a change on their side rarely makes a win appear.
fn resources<L: Layout>(obs: Observation<'_, L>, me: Seat) -> u64 {
    let mut h = DefaultHasher::new();
    obs.turn().number().hash(&mut h);
    obs.turn().step().hash(&mut h);
    obs.player(me).hash(&mut h);
    for slot in L::Slot::all() {
        let object = obs.object(slot);
        let mine = match object.zone() {
            Zone::Hand | Zone::Battlefield | Zone::Graveyard => true,
            Zone::Library => obs.knows(slot),
            _ => false,
        };
        if mine && obs.controller_or_owner(slot) == Some(me) {
            slot.hash(&mut h);
            object.hash(&mut h);
        }
    }
    h.finish()
}

impl<L: Layout> LongSearch<L> {
    /// The plan's next answer, where it is among the candidates of `d`. The plan is dropped
    /// when it is not, and when its last answer is given.
    pub(super) fn follow_plan(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Option<Choice> {
        let following = self.plan.is_some();
        let choice = super::robust::follow_live(&mut self.plan, d.decider, obs, d);
        // A plan dropped as it gave an answer gave its last one; one dropped with no answer
        // did not fit the decision.
        if following && choice.is_some() && self.plan.is_none() {
            self.proving.stats.completed += 1;
        }
        choice
    }

    /// The share of the decision's work the prover gets if `d` is a planning point: with
    /// [`Options::prove`](super::Options::prove) and no plan, the agent's own priority in a
    /// main phase of its own turn with an empty stack, the turn search's root. A player with
    /// no way to win but damage ([`vellum_engine::GameTable::has_win_goal`]) has planning
    /// points only while an opponent's life is at most [`LETHAL_WATCH`], so a player who is
    /// not near a win never runs the prover, even when the opponent's deck holds a win.
    pub(super) fn plans_here(&self, obs: Observation<'_, L>, d: &Decision<L>) -> Option<u64> {
        let root = self.settings.family.options.prove
            && self.plan.is_none()
            && d.kind == DecisionKind::Priority
            && d.decider == d.player
            && d.player == obs.turn().active()
            && matches!(
                obs.turn().step(),
                TurnStep::PrecombatMain | TurnStep::PostcombatMain
            )
            && obs.stack().is_empty();
        if !root {
            return None;
        }
        if self.table.has_win_goal(d.player) {
            return Some(PROVE_SHARE);
        }
        let low = (obs.players().in_seat_order())
            .any(|p| p != d.player && obs.player(p).life().quantity_i64() <= LETHAL_WATCH);
        low.then_some(LETHAL_SHARE)
    }

    /// The engine steps the agent's prover has spent in the game so far
    /// ([`Options::prove`](super::Options::prove)).
    pub fn prover_steps(&self) -> u64 {
        self.proving.spent
    }

    /// What the agent's prover has done in the game so far ([`ProverStats`]).
    pub fn prover_stats(&self) -> ProverStats {
        ProverStats {
            steps: self.proving.spent,
            ..self.proving.stats
        }
    }

    /// Whether the agent is following a proven plan ([`Options::prove`](super::Options::prove)):
    /// it adopted one at a planning point and has answers of it still to give.
    pub fn follows_plan(&self) -> bool {
        self.plan.is_some()
    }

    /// Plans for the wins proven from `d` with half of `1 / share` of the decision's work, in
    /// a world dealt from `obs` as [`LongSearch::shortcut_root`] deals its world: up to
    /// [`super::robust::PLANS`] distinct proofs (see [`Prover::prove_several`]). Also the steps
    /// the prover spent, which the decision's search does not get: none where the agent's
    /// resources are those of a planning point this turn that already failed with as many
    /// steps.
    #[cold]
    #[inline(never)]
    pub(super) fn prove_plans(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
        share: u64,
    ) -> (Vec<Plan<L>>, u64) {
        let settings = ProveSettings {
            turns: PLAN_TURNS,
            steps: self.settings.work / share / 2,
            max_depth: PLAN_DEPTH,
        };
        let key = resources(obs, d.decider);
        if (self.proving).failed(obs.turn().number(), key, settings.steps) {
            return (Vec::new(), 0);
        }
        let world = obs.determinize(&self.table, &mut decision.rng(self.seed));
        let mut x = Scratch::new();
        let proofs = Prover::new(&self.table, d.decider, settings).prove_several(
            &world,
            d,
            super::robust::PLANS,
            &mut x,
        );
        let spent = x.counts.decision_work();
        self.proving.spent += spent;
        self.proving.stats.attempts += 1;
        self.proving.stats.proofs += u64::from(!proofs.is_empty());
        if proofs.is_empty() {
            self.proving.failed.push((key, settings.steps));
        }
        let plans = (proofs.into_iter())
            .map(|proof: Proof<L>| Plan::new(proof, obs))
            .collect();
        (plans, spent)
    }

    /// The first answer of `plan`, proven from `d`, which then becomes the plan the agent
    /// follows; none if it is not among the candidates.
    pub(super) fn adopt(
        &mut self,
        mut plan: Plan<L>,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Option<Choice> {
        let choice = plan.follow(obs, d);
        // The proof's first answer is always to `d`, in a world dealt from `obs`.
        debug_assert!(
            choice.is_some(),
            "a proof's first answer is among the candidates"
        );
        if choice.is_some() {
            self.proving.stats.adopted += 1;
            if plan.is_done() {
                self.proving.stats.completed += 1;
            } else {
                self.plan = Some(plan);
            }
        }
        choice
    }
}

impl<L: Layout> LongSearch<L> {
    /// The opponent to run the threat check against at `d`, if any: with
    /// [`Options::prove`](super::Options::prove), at the agent's own priority, the controller
    /// of the topmost spell or ability on the stack that an opponent controls, or else the
    /// active player in their end step; and only where that opponent holds a way to win other
    /// than damage.
    pub(super) fn threat_here(&self, obs: Observation<'_, L>, d: &Decision<L>) -> Option<Seat> {
        if !self.settings.family.options.prove
            || d.kind != DecisionKind::Priority
            || d.decider != d.player
        {
            return None;
        }
        let me = d.player;
        let opponent = (obs.stack().iter().rev())
            .map(vellum_engine::state::StackEntry::controller)
            .find(|&seat| obs.shown().are_opponents(me, seat))
            .or_else(|| {
                let active = obs.turn().active();
                (obs.shown().are_opponents(me, active) && obs.turn().step() == TurnStep::End)
                    .then_some(active)
            })?;
        self.table.has_win_goal(opponent).then_some(opponent)
    }

    /// The threat check against `opponent` at `d` ([`threat::counter`]): an answer that stops
    /// the opponent's proven win, if one does, and the steps it spent, which the decision's
    /// search does not get.
    #[cold]
    #[inline(never)]
    pub(super) fn threat_check(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
        opponent: Seat,
    ) -> (Option<Choice>, u64) {
        let root = self.root();
        let answers = || {
            let scores = root.scores(&self.table, obs, d);
            let mut answers: Vec<Choice> = (0..d.len())
                .filter_map(|i| u16::try_from(i).ok().map(Choice))
                .filter(|&c| threat::is_answer(d, c))
                .collect();
            sorting::by_key(&mut answers, |&c| {
                std::cmp::Reverse(scores.get(usize::from(c.index())).copied().flatten())
            });
            answers
        };
        let settings = ThreatSettings {
            prove: ProveSettings {
                steps: self.settings.work / THREAT_SHARE,
                ..THREAT.prove
            },
            ..THREAT
        };
        let me = d.player;
        let table = &self.table;
        let follow =
            |s: &State<L>, d: &Decision<L>| root.choose(table, Observation::new(s, d.decider), d);
        let mut x = Scratch::new();
        let mut rng = decision.rng(self.seed ^ THREAT_SALT);
        let answer = threat::counter(
            table, me, opponent, obs, d, &mut rng, settings, answers, follow, &mut x,
        );
        // The root policy's shortcut trials, for the answers' order and the player's own choices
        // while playing on, are part of the check's work.
        root.charge_shortcuts(&mut x);
        let spent = x.counts.decision_work();
        self.proving.spent += spent;
        (answer, spent)
    }
}
