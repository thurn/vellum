//! A proven win the agent is following ([`Options::prove`](super::Options::prove)): the line
//! of its own answers that the win prover ([`crate::prove`]) found at a planning point, played
//! one answer at a time while each is among the candidates of the agent's next decision.
//!
//! The prover searched a world dealt from the agent's observation, in which every card the
//! agent did not know was dealt at random into its slot. A slot the agent did not know when it
//! planned (a library card, say) can hold another card in the real game, so an answer naming
//! one is followed by the card it held in the proving world: the first candidate naming a card
//! the agent now knows to be that card. Each such slot is then the real slot found for it for
//! the rest of the plan, so a pile picked by card is put in order by the same cards.

use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, Layout, Observation, Scratch, State, TurnStep,
};

use super::{LongSearch, names_slot, with_slot};
use crate::AgentDecision;
use crate::prove::{Planned, Proof, ProveSettings, Prover, find};

/// The rest of a proven line, and how its slots map to the real game's.
#[derive(Clone, Debug)]
pub(super) struct Plan<L: Layout> {
    /// The answers still to give, the next one last.
    rest: Vec<Planned<L>>,
    /// The slots of the proving world the agent did not know when it planned, each with the
    /// definition it held there ([`vellum_engine::definition::Definition::key`]'s index).
    unknown: Vec<(L::Slot, usize)>,
    /// Slots of the proving world already found in the real game, with the real slot.
    found: Vec<(L::Slot, L::Slot)>,
}

impl<L: Layout> Plan<L> {
    /// The plan of `proof`, proven in `world`, dealt from `obs`. Its first answer is to the
    /// decision the proof was asked from.
    pub(super) fn new(proof: Proof<L>, world: &State<L>, obs: Observation<'_, L>) -> Self {
        let mut unknown = Vec::new();
        for planned in &proof.line {
            if let Some(slot) = slot_of(planned)
                && !obs.knows(slot)
                && !unknown.iter().any(|&(s, _)| s == slot)
            {
                unknown.push((slot, world.definition(slot).key().index()));
            }
        }
        let mut rest = proof.line;
        rest.reverse();
        Self {
            rest,
            unknown,
            found: Vec::new(),
        }
    }

    /// Whether every answer has been given.
    pub(super) fn is_done(&self) -> bool {
        self.rest.is_empty()
    }

    /// The candidate of `d` that the plan's next answer names, which it then gives up, or
    /// none if no candidate is that answer.
    pub(super) fn follow(&mut self, obs: Observation<'_, L>, d: &Decision<L>) -> Option<Choice> {
        let next = self.rest.last()?;
        let choice = match slot_of(next) {
            None => find(d, next),
            Some(slot) => {
                if let Some(&(_, real)) = self.found.iter().find(|&&(s, _)| s == slot) {
                    find(d, &retarget(next, real))
                } else if let Some(&(_, card)) = self.unknown.iter().find(|&&(s, _)| s == slot) {
                    let (c, real) = self.by_card(obs, d, next, card)?;
                    self.found.push((slot, real));
                    Some(c)
                } else {
                    find(d, next)
                }
            }
        }?;
        self.rest.pop();
        Some(choice)
    }

    /// The first candidate of `d` that is `planned` with its slot replaced by one the agent
    /// knows to hold the definition `card` and no earlier answer was found in, with that slot.
    fn by_card(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        planned: &Planned<L>,
        card: usize,
    ) -> Option<(Choice, L::Slot)> {
        (0..d.len()).find_map(|i| {
            let c = Choice(u16::try_from(i).ok()?);
            let slot = match d.candidates {
                Candidates::Objects(_) => d.candidates.object(c),
                _ => d.candidates.option(c).and_then(names_slot),
            }?;
            let fits = obs.knows(slot)
                && obs.shown().definition(slot).key().index() == card
                && !self.found.iter().any(|&(_, real)| real == slot)
                && find(d, &retarget(planned, slot)) == Some(c);
            fits.then_some((c, slot))
        })
    }
}

/// The slot an answer names, if any.
fn slot_of<L: Layout>(planned: &Planned<L>) -> Option<L::Slot> {
    match *planned {
        Planned::Object(slot) => Some(slot),
        Planned::Option(option) => names_slot(option),
        Planned::Index(_) => None,
    }
}

/// `planned` naming `to` in place of its slot.
fn retarget<L: Layout>(planned: &Planned<L>, to: L::Slot) -> Planned<L> {
    match *planned {
        Planned::Object(_) => Planned::Object(to),
        Planned::Option(option) => Planned::Option(with_slot(option, to)),
        Planned::Index(c) => Planned::Index(c),
    }
}

/// The share of a decision's work spent at a planning point: an eighth. The prover may spend
/// half of it, and the paired games that choose among its plans ([`super::robust`]) the rest.
pub(super) const PROVE_SHARE: u64 = 8;

/// The prover's settings at a planning point: through the agent's next turn in a two-player
/// game, in at most 40 of its own decisions.
const PLAN_TURNS: u16 = 2;
const PLAN_DEPTH: u16 = 40;

impl<L: Layout> LongSearch<L> {
    /// The plan's next answer, where it is among the candidates of `d`. The plan is dropped
    /// when it is not, and when its last answer is given.
    pub(super) fn follow_plan(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Option<Choice> {
        let plan = self.plan.as_mut()?;
        let choice = if d.decider == d.player {
            plan.follow(obs, d)
        } else {
            None
        };
        if choice.is_none() || plan.is_done() {
            self.plan = None;
        }
        choice
    }

    /// Whether `d` is a planning point: with [`Options::prove`](super::Options::prove) and no
    /// plan, the agent's own priority in a main phase of its own turn with an empty stack, the
    /// turn search's root.
    pub(super) fn plans_here(&self, obs: Observation<'_, L>, d: &Decision<L>) -> bool {
        self.settings.family.options.prove
            && self.plan.is_none()
            && d.kind == DecisionKind::Priority
            && d.decider == d.player
            && d.player == obs.turn().active()
            && matches!(
                obs.turn().step(),
                TurnStep::PrecombatMain | TurnStep::PostcombatMain
            )
            && obs.stack().is_empty()
    }

    /// Plans for the wins proven from `d` in a world dealt from `obs` as
    /// [`LongSearch::combo_root`] deals its world, up to [`super::robust::PLANS`] that differ
    /// in their first answer or their pile, and the steps the prover spent, which the
    /// decision's search does not get.
    #[cold]
    #[inline(never)]
    pub(super) fn prove_plans(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
    ) -> (Vec<Plan<L>>, u64) {
        let world = obs.determinize(&self.table, &mut decision.rng(self.seed));
        let settings = ProveSettings {
            turns: PLAN_TURNS,
            steps: self.settings.work / PROVE_SHARE / 2,
            max_depth: PLAN_DEPTH,
        };
        let mut x = Scratch::new();
        let proofs = Prover::new(&self.table, d.decider, settings).prove_several(
            &world,
            d,
            super::robust::PLANS,
            &mut x,
        );
        let plans = (proofs.into_iter())
            .map(|proof: Proof<L>| Plan::new(proof, &world, obs))
            .collect();
        (plans, x.counts.decision_work())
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
        if choice.is_some() && !plan.is_done() {
            self.plan = Some(plan);
        }
        choice
    }
}
