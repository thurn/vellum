//! The answer to the real decision: the default answer, the prover's plan, the shortcuts and
//! the search, and the guard that holds the default against the search.

use super::LongSearch;
use super::adaptive::Adaptive;
use super::family::{Method, Options};
use super::rounds::{root_stats, totals};
use super::trace::{Capture, Phases};
use super::tree::Tree;
use crate::combat;
use crate::rollout::RolloutPolicy;
use crate::trees::{Kept, passes_own_stack, passes_quiet_main};
use crate::{Agent, AgentDecision, ExpertAgent, Search};
use vellum_engine::card::{Purpose, Quantities};
use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Zone,
};

impl<L: Layout> LongSearch<L> {
    /// Rollouts with goals never build a pile, so they miss the value of
    /// saving its win trigger. Leave both building the pile and spending
    /// the trigger early to a plan that passed the response check.
    pub(super) fn needs_plan(&self, obs: Observation<'_, L>, d: &Decision<L>, c: Choice) -> bool {
        let options = self.settings.family.options;
        if !options.prove
            || !options.goals
            || d.kind != DecisionKind::Priority
            || d.decider != d.player
        {
            return false;
        }
        let Some(Opt::Cast { slot, how }) = d.candidates.option(c) else {
            return false;
        };
        let face = how.face();
        let policy = self.policy.view(&self.table, obs, d.player, false);
        policy
            .info(slot)
            .is_some_and(|info| info.empties_own || policy.saves_library_win(info, face))
    }

    /// Whether `c` spends a card, sacrifices its source, or discards the player's hand only
    /// for temporary mana that no visible follow-up or response can spend before it empties.
    pub(super) fn wastes_temporary_mana(
        &self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        c: Choice,
    ) -> bool {
        if d.kind != DecisionKind::Priority || d.decider != d.player {
            return false;
        }
        let Some(opt) = d.candidates.option(c) else {
            return false;
        };
        self.policy
            .view(&self.table, obs, d.player, false)
            .wastes_temporary_mana(opt)
    }

    /// The default answer at the real decision: with `combat`, the combat planner's, else
    /// the live expert's or the root policy's ([`Family::root_policy`]).
    fn default_answer(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
        combat: bool,
    ) -> Choice {
        let root = self.root_policy.as_ref().unwrap_or(&self.policy);
        let choice = match &mut self.expert {
            _ if combat => self
                .combat_plan
                .choose(&self.table, root, obs, d, self.seed, decision),
            Some(expert) => expert.choose(obs, d, decision),
            None => root.choose(&self.table, obs, d),
        };
        if self.wastes_temporary_mana(obs, d, choice) {
            root.choose(&self.table, obs, d)
        } else {
            choice
        }
    }

    pub(super) fn choose_traced(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        at: AgentDecision,
        capture: Option<&mut Capture<L>>,
    ) -> Choice {
        let decision = at;
        if at != self.decision {
            // A game resumed, or taken back by an undo: what was kept from the decisions
            // before belongs to another line of play.
            self.kept = None;
            self.plan = None;
            self.combat_plan = combat::Plan::default();
            if self.expert.is_some() {
                self.expert = Some(ExpertAgent::new(&self.table, self.seed));
            }
        }
        self.decision = decision.next();
        self.last = None;
        let kept = self.kept.take();
        if d.len() < 2 {
            return Choice(0);
        }
        if let Some(c) = self.follow_plan(obs, d) {
            return c;
        }
        if d.prompt.orders_library_bottom() {
            return Choice(0);
        }
        if let Some(c) = crate::throws::answer(self.root(), &self.table, d, || obs) {
            return c;
        }
        if !self.policy.shortcuts().is_empty()
            && let Some(c) = self.shortcut_root(obs, d, decision)
        {
            return c;
        }
        let mut held = None;
        let (plans, mut proving, share) = match self.plans_here(obs, d) {
            Some(share) => {
                let (plans, proving) = self.prove_plans(obs, d, decision, share);
                (plans, proving, share)
            }
            None => (Vec::new(), 0, 1),
        };
        if plans.is_empty()
            && proving == 0
            && let Some(opponent) = self.threat_here(obs, d)
        {
            (held, proving) = self.threat_check(obs, d, decision, opponent);
        }
        if proving == 0 {
            return self.search_root(obs, d, decision, kept, capture, held);
        }
        // The prover's steps came out of this decision's work, so the search gets the rest.
        // With plans to choose among, the plan check that chooses ([`robust`]) gets the rest
        // of the prover's share.
        let full = self.settings.work;
        let spend = if plans.is_empty() {
            proving
        } else {
            proving.max(full / share)
        };
        self.settings.work = full.saturating_sub(spend).max(1);
        let champion = self.search_root(obs, d, decision, kept, capture, held);
        self.settings.work = full;
        if plans.is_empty() {
            return champion;
        }
        match self.robust_plan(obs, d, decision, plans, spend - proving) {
            Some(chosen) => self.adopt(chosen, obs, d).unwrap_or(champion),
            None => champion,
        }
    }

    /// The answer at a decision the agent can settle without searching once
    /// it has checked for a proven win.
    fn direct_answer(&self, obs: Observation<'_, L>, d: &Decision<L>) -> Option<Choice> {
        let options = self.settings.family.options;
        // A rollout cannot build a pile, so its result cannot tell us whether
        // to put the pile spell back or mulligan a hand that can cast it.
        let library_goal = || {
            options.goals
                && self
                    .table
                    .win_goal(d.player)
                    .contains(Quantities::OWN_LIBRARY)
        };
        let opening = (d.kind == DecisionKind::KeepOrMulligan
            || d.prompt.purpose == Purpose::PutOnBottom)
            && library_goal();
        if options.sure
            && (opening
                || d.kind == DecisionKind::ChooseUpTo
                || (d.kind == DecisionKind::YesNo && d.prompt.purpose == Purpose::MaySearch))
        {
            return Some(self.root().choose(&self.table, obs, d));
        }
        if passes_quiet_main(obs, d) {
            // Passing in the first main phase normally commits us to passing here.
            // Rollouts that cannot build a pile can overvalue waiting even with a
            // land available. Take the last land drop before giving up the turn.
            if library_goal() {
                let c = self.root().choose(&self.table, obs, d);
                if matches!(
                    d.candidates.option(c),
                    Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
                ) {
                    return Some(c);
                }
            }
            return Some(Choice(0));
        }
        passes_own_stack(obs, d).then_some(Choice(0))
    }

    /// The answer to `d` past the prover: the shortcuts and the search. `held`, an answer the
    /// threat check found to stop an opponent's proven win, is the anchor's default answer,
    /// and the guard holds it against every other answer of the search.
    fn search_root(
        &mut self,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        decision: AgentDecision,
        kept: Option<Kept<L, Tree<L>>>,
        capture: Option<&mut Capture<L>>,
        held: Option<Choice>,
    ) -> Choice {
        let options = self.settings.family.options;
        if let Some(c) = held
            && !options.anchor
        {
            return c;
        }
        if let Some(c) = self.direct_answer(obs, d) {
            return c;
        }
        if held.is_none()
            && d.kind == DecisionKind::Priority
            && d.decider == d.player
            && d.candidates.option(Choice(0)) == Some(Opt::Pass)
            && (1..d.len()).all(|i| self.wastes_temporary_mana(obs, d, Choice::at(i)))
        {
            return Choice(0);
        }
        let method = self.settings.family.method;
        if matches!(method, Method::Turn | Method::TurnBudget)
            && Adaptive::plans(self.adaptive.as_ref())
            && d.kind == DecisionKind::Priority
            && d.player == obs.turn().active()
            && obs.stack().is_empty()
        {
            return self.choose_turn(obs, d, decision, capture);
        }
        let (mut trees, chain) = kept
            .and_then(|k| self.descend(k, obs, d))
            .unwrap_or_else(|| (self.plant(obs, d, decision), decision));
        let inherited = trees.iter().map(Tree::visits).sum();
        // The default answers from the player's observation, independently of the search trees.
        let combat_default =
            held.is_none() && options.anchor && options.combat && combat::handles(d.kind);
        let default = (options.anchor)
            .then(|| held.unwrap_or_else(|| self.default_answer(obs, d, decision, combat_default)));
        let guards = |b: Choice| match held {
            Some(h) => b != h,
            None => {
                default.is_some_and(|g| guarded(&self.table, self.root(), obs, d, g, b, options))
            }
        };
        if let Some(capture) = capture.as_ref() {
            capture.start(&mut trees);
        }
        let (iterations, mut work, checked, pilot) =
            self.grow_decision(&mut trees, default, guards, d);
        let mut phases = Phases::default();
        for tree in &trees {
            phases.add(tree.phases().since(tree.begun));
        }
        if let Some(capture) = capture {
            capture.finish(&mut trees);
        }
        let (visits, rewards) = totals(&trees);
        let best = Choice::at(self.pick(&trees));
        let means = crate::mcts::tree_means(visits.len(), root_stats(&trees));
        let anchor = default.and_then(|g| {
            let search = checked.or(guards(best).then_some(best))?;
            let (check, spent) = self.check_challenger(&trees, obs, decision, [search, g], work);
            work += spent;
            phases.paired += spent;
            Some(check)
        });
        let mut choice = anchor.map_or(best, |a| a.played());
        if crate::stop::starved(visits.iter().copied())
            || self.needs_plan(obs, d, choice)
            || self.wastes_temporary_mana(obs, d, choice)
        {
            choice = self.root().choose(&self.table, obs, d);
        }
        if combat_default && default != Some(choice) {
            // The rest of the plan assumed that we made the declaration it chose.
            self.combat_plan = combat::Plan::default();
        }
        self.last = Some(Search {
            decision,
            chain,
            rollouts: u32::try_from(iterations + 2 * anchor.and_then(|a| a.pairs).unwrap_or(0))
                .unwrap_or(u32::MAX),
            inherited,
            work,
            visits,
            rewards,
            means,
            anchor,
            turn: None,
            phases: Some(phases),
            adaptive: None,
        });
        if let Some(adaptive) = self.adaptive.as_mut() {
            adaptive.record_pilot(pilot);
        }
        if trees.iter().all(|tree| tree.expanded(choice)) {
            self.kept = Some(Kept::new(trees, chain, choice, obs, d));
        }
        choice
    }
}

/// Whether an anchored search ([`Options::anchor`]) plays the default answer to
/// decision `d`, seen in `obs`, over its own choice `search` unless that choice leads
/// clearly. Without `guard` this covers a cast where greedy would pass, as Deep Seer once cast
/// Oust on its own token. Not spending a card on a coin flip is nearly free. Elsewhere
/// greedy's answers cost: in run-003's games of the leading family at 10M steps, searched
/// again from fresh seeds, the search's own choice led greedy's answer by about 0.003 at other
/// priority decisions (some 20 a game) and by about 0.002 at targets, objects and the other
/// questions (some 13 a game), so guarding those would cost 0.04 to 0.07 a game.
///
/// Not a card `policy` is told never to cast ([`crate::CardInfo::never_cast`], Mana Crypt, and
/// with [`Options::goals`] a spell that empties its caster's library): greedy passes on it by
/// a rule for its own play, not judgment, and the search keeps its say.
/// Those were half the switches of the fair `pimc72/hidden/rollout/tuned@30M` (by-bzy).
///
/// With `guard` ([`Options::guard`]), hold against any different attacker declaration
/// ([CR 508.1a](https://yawgatog.com/resources/magic-rules/#R5081a): "The active player
/// chooses which creatures that they control, if any, will attack"), any choice of up to
/// a number of objects, and picks from the player's own hand except for mulligan bottoms.
/// At priority, hold against a cast or activation scored at 0 or less by the rollout policy,
/// regardless of greedy's answer, with the same `never_cast` exemption, and against passing
/// when greedy's answer is a land play.
///
/// With [`Options::combat`], hold the planner's answer at combat declarations and targets.
/// With [`Options::expert`], hold the default at every decision.
/// With [`Options::first`], hold the default at every decision while keeping the `never_cast`
/// exemption for casts.
pub fn guarded<L: Layout>(
    t: &GameTable,
    policy: &RolloutPolicy,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    default: Choice,
    search: Choice,
    options: Options,
) -> bool {
    let eligible = |slot: L::Slot| {
        obs.card(slot)
            .is_none_or(|card| !policy.rules().never_casts(policy.values().get(card)))
    };
    if options.first {
        return search != default
            && !matches!(d.candidates.option(search), Some(Opt::Cast { slot, .. }) if !eligible(slot));
    }
    if options.expert || (options.combat && combat::handles(d.kind)) {
        return search != default;
    }
    if !options.guard {
        return d.kind == DecisionKind::Priority
            && d.candidates.option(default) == Some(Opt::Pass)
            && matches!(d.candidates.option(search), Some(Opt::Cast { slot, .. }) if eligible(slot));
    }
    if search == default {
        return false;
    }
    match d.kind {
        DecisionKind::Priority => match d.candidates.option(search) {
            Some(action @ (Opt::Cast { slot, .. } | Opt::Activate { slot, .. })) => {
                eligible(slot) && policy.view(t, obs, d.player, false).action(action) <= 0
            }
            // A land play the rollout policy scores above passing is held against passing:
            // the turn's land drop is gone once the turn ends ([CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052): "A player
            // can normally play one land during their turn"), and a search that sees every
            // line win eventually scores passing and the land play alike, so a tiny lead
            // for passing is noise. Passing then needs the anchor's margin to win.
            Some(Opt::Pass) => matches!(
                d.candidates.option(default),
                Some(Opt::PlayLand(_) | Opt::PlayLandFace { .. })
            ),
            _ => false,
        },
        DecisionKind::Attacker | DecisionKind::ChooseUpTo => true,
        DecisionKind::ChooseObject => {
            d.prompt.purpose != Purpose::PutOnBottom
                && matches!(&d.candidates, Candidates::Objects(slots) if !slots.is_empty())
                && d.object_candidates().all(|slot| {
                    let object = obs.object(slot);
                    object.zone() == Zone::Hand && object.owner() == Some(d.player)
                })
        }
        _ => false,
    }
}
