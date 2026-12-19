//! The expert system (Milestone 1 decision 6): prioritized rules with card knowledge that was
//! tuned on the WU Control mirrors, cb8d5d5f's and the Vintage deck's before it, decks that
//! have since been removed. It decides from its
//! [`Observation`] only. It looks further in two places, on engine copies of a
//! determinization: combat ([`crate::combat`]), where it plays out the attacks and blocks it weighs,
//! for combat math and lethal checks; and a payment plan, where it reads which sources each
//! plan would tap.
//!
//! The rules, in brief:
//!
//! - Counterspell discipline: counter a spell worth it, a softer counter only when its
//!   controller can't pay (Mana Tithe first when that leaves too little for No More Lies) or,
//!   for Reprieve, can't cast it again this turn, the cheapest that works first; with one
//!   counter left, only a major threat. Subtlety answers a creature or planeswalker spell,
//!   evoked only for one that would win. A minor spell waits rather than tap the counter's
//!   mana.
//! - Flash threats (Sphinx, Malcolm, The Wandering Emperor, Snapcaster Mage) and Thirst for
//!   Discovery wait for the opponent's end step or attack, unless the opponent cannot
//!   counter now or we need the blocker; instant-speed removal waits for an attacker or the
//!   end step unless its target is urgent. In response to a wheel or to Elite Spellbinder's
//!   trigger, what we could cast is cast.
//! - Teferi first, so nothing after him can be countered; Mana Crypt only while short of lands
//!   for the spells in hand; Overlord in full unless blockers are needed now; a wheel only for
//!   card advantage, never when winning or (but for a big gain) far behind; Strip Mine on an
//!   opponent short of lands; Thieving Skydiver kicked only for an artifact worth taking;
//!   Swift Reconfiguration never on Jace, Vryn's Prodigy; Aang's Iceberg never on an
//!   impending Overlord; Get Lost never on a Sphinx that would come back as a token; bounces
//!   on tokens and costly permanents, not on enters-the-battlefield creatures, Mana Crypt or
//!   a Swift Reconfiguration they could flash straight back.
//! - A counterspell we have seen, in their hand or in our Elite Spellbinder's exile, holds
//!   back our major threats; facing No More Lies, a major threat goes first, while we can
//!   still pay its {3}.
//! - Planeswalkers are worth their loyalty, more near an ultimate, and a Jace, Wielder of
//!   Mysteries near a win by decking most of all. Ours: an ultimate when it is there (Jace,
//!   Wielder's only when it wins); protect the walker when the opponent's creatures threaten
//!   it, bounce a blocker to open lethal, else grow or draw. No draw by choice once the
//!   library runs low, and no milling an opponent whose Jace, Wielder could still win.
//! - Dead on board, every removal and bounce aims at the creature that would kill us.
//! - Everything else is the rollout policy's ([`RolloutPolicy`]), valuing permanents as the
//!   expert does ([`appraise`]).

mod board;
mod casting;
mod choices;
mod combat;
mod lethal;
mod main_phase;
mod respond;
mod their_turn;
mod walkers;
use crate::combat::{Plan, Sim};
use combat::ExpertCombat;

use std::cell::OnceCell;
use vellum_engine::layout::Queue;
use vellum_engine::{Large, Layout, Small};

use vellum_card_names::names;
use vellum_engine::card::{FaceIx, Purpose, Types};
use vellum_engine::state::StackEntry;
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Observation, Opt, Scratch, Seat, Step, TurnStep,
    apply, next,
};

use crate::rollout::{Inline, Policy, RolloutPolicy, best};
use crate::{Agent, AgentDecision, Widen};

/// The most lands we cast Mana Crypt with.
const CRYPT_LANDS: i32 = 3;

/// The least value of a spell that is a major threat: worth the last counterspell, and worth
/// tapping out for.
const MAJOR: i32 = 60;

/// The least value of a spell worth a counterspell while another stays in hand.
const COUNTER_SPARE: i32 = 45;

/// The least value of a spell worth Mana Tithe while its controller can't pay.
const TITHE_MIN: i32 = 35;

/// The least a card on top of a library must be worth in hand to be kept there.
const DRAW_MIN: i32 = 30;

/// The library a Jace, Wielder of Mysteries wins from, near enough: at most this many cards.
const JACE_LIBRARY: usize = 12;

/// The library a Jace, Wielder of Mysteries mills its controller's opponent out of, near
/// enough.
const JACE_MILLS: usize = 15;

/// What a Jace, Wielder of Mysteries about to win is worth, before its loyalty.
const JACE_WINS: i32 = 150;

/// The removal spells: Oust, and those that take a permanent without giving life back (Winds
/// of Abandon gives a basic land, cast for one target; overloaded, it is a sweeper).
const REMOVAL: &[&str] = &[
    names::OUST,
    names::GET_LOST,
    names::AANGS_ICEBERG,
    names::SWIFT_RECONFIGURATION,
    names::SINK_INTO_STUPOR,
    names::PORTABLE_HOLE,
    names::WINDS_OF_ABANDON,
    names::FRACTURED_IDENTITY,
];

/// The Map tokens Get Lost creates, and the back face of Jace, Vryn's Prodigy.
const MAP_TOKEN: &str = "Map Token";
const JACE_TELEPATH_UNBOUND: &str = "Jace, Telepath Unbound";

/// The expert, for one game: the table, the rollout policy it builds on and falls back to,
/// the seed its combat simulations deal hidden cards from, and their working memory.
#[derive(Debug)]
pub struct ExpertAgent<L: Layout = Small> {
    table: GameTable,
    policy: RolloutPolicy,
    seed: u64,
    x: Scratch<L>,
    plan: Plan<L>,
}

impl<L: Layout> ExpertAgent<L> {
    pub fn new(t: &GameTable, seed: u64) -> ExpertAgent<L> {
        ExpertAgent {
            table: t.clone(),
            policy: RolloutPolicy::new(t),
            seed,
            x: Scratch::unchecked(),
            plan: Plan::default(),
        }
    }
}

/// The same expert in [`Large`]: its seed and combat plan go on as they were.
impl Widen for ExpertAgent<Small> {
    type Large = ExpertAgent<Large>;

    fn widen(&self) -> ExpertAgent<Large> {
        ExpertAgent {
            table: self.table.clone(),
            policy: self.policy.clone(),
            seed: self.seed,
            x: Scratch::unchecked(),
            plan: self.plan.widen(),
        }
    }
}

impl<L: Layout> Agent<L> for ExpertAgent<L> {
    fn choose(&mut self, obs: Observation<'_, L>, d: &Decision<L>, at: AgentDecision) -> Choice {
        let t = &self.table;
        // A decision of a player whose turn the agent's player controls (CR 724) is the
        // policy's, which picks what it ranks lowest for that player: every rule below plays
        // for the decision's player.
        if d.decider != d.player {
            return self.policy.decide(t, obs, d, true);
        }
        let mut rng = at.rng(self.seed);
        if !self.policy.shortcuts().is_empty() {
            // The shortcut rule comes first, in one world dealt as `LongSearch` deals it.
            let world = obs.determinize(t, &mut at.rng(self.seed));
            let answer = crate::shortcut::rule(t, &world, d, &self.policy, true);
            self.policy.forget_shortcut_work();
            if let Some(c) = answer {
                return c;
            }
        }
        let e = Expert::new(self.policy.view(t, obs, d.player, true));
        match d.kind {
            DecisionKind::Priority => best(d, |c| c.option().map(|o| e.action(o))),
            DecisionKind::Attacker
            | DecisionKind::AttackTarget
            | DecisionKind::Blocker
            | DecisionKind::BlockTarget => {
                let start = obs.determinize(t, &mut rng);
                Sim::<_, ExpertCombat>::new(t, &self.policy, &mut self.x, d.player, &mut self.plan)
                    .choose(&start, d)
            }
            DecisionKind::YesNo if d.prompt.purpose == Purpose::PayLife => e.pay_life(d),
            DecisionKind::YesNo => e
                .yes_no(d)
                .unwrap_or_else(|| self.policy.decide(t, obs, d, true)),
            DecisionKind::ChooseUpTo => e
                .choose_up_to(d)
                .unwrap_or_else(|| self.policy.decide(t, obs, d, true)),
            DecisionKind::Target => e
                .target(d)
                .unwrap_or_else(|| self.policy.decide(t, obs, d, true)),
            DecisionKind::TargetCount if e.bouncing() => {
                // Teferi's −3 draws a card whatever it returns: return nothing not worth it.
                let worth = e.deadly_crypt().is_some()
                    || e.bounce_spec().is_some_and(|(spec, words)| {
                        e.permanents(e.opp())
                            .filter(|&s| e.obs().matches(t, &spec.filter, s, &words))
                            .any(|s| e.bounce_value(s) >= 15)
                    });
                best(d, |c| match c.option() {
                    Some(Opt::Number(n)) => {
                        let n = vellum_engine::UnsignedNumber::to_i32_saturating(n);
                        Some(if worth { n } else { -n })
                    }
                    _ => None,
                })
            }
            DecisionKind::PaymentPlan => {
                let mut start = obs.determinize(t, &mut rng);
                let mut inline = Inline {
                    policy: &self.policy,
                    t,
                };
                let x = &mut self.x;
                // A payment a resolving spell asks for is seen from a paused body; only a
                // casting's payment is the state's own open decision.
                if next(&mut start, t, x, &mut inline) != Step::Decide(d.clone()) {
                    return self.policy.decide(t, obs, d, true);
                }
                best(d, |c| {
                    let Some(Opt::Plan(i)) = c.option() else {
                        return None;
                    };
                    // What each plan leaves untapped: a look at the payment, not ahead.
                    let mut s = start.clone();
                    apply(&mut s, t, x, &mut inline, Choice(i.into()));
                    let after = Expert::new(self.policy.view(
                        t,
                        Observation::new(&s, d.decider),
                        d.player,
                        true,
                    ));
                    Some(after.castable())
                })
            }
            // Crew with the creatures that could not attack anyway, then the least valuable.
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::Crew => best(d, |c| {
                let slot = c.object()?;
                let sick = obs.object(slot).is_summoning_sick();
                Some(i32::from(sick) * 1000 - e.value(slot))
            }),
            DecisionKind::ChooseObject => e
                .take_from_hand(d)
                .unwrap_or_else(|| self.policy.decide(t, obs, d, true)),
            DecisionKind::X => e
                .x(d)
                .unwrap_or_else(|| self.policy.decide(t, obs, d, true)),
            _ => self.policy.decide(t, obs, d, true),
        }
    }
}

/// What a permanent is worth to the expert, where it differs from the rollout policy's
/// `base`: a planeswalker is worth half its card's value and 6 a loyalty counter, and 40
/// more within three of its ultimate, so that
/// one about to die counts for less than one about to ultimate; a permanent the other side's
/// Swift Reconfiguration has made a Vehicle no one will crew is worth little, as is a Mana
/// Crypt whose controller no longer needs the mana it costs them life for.
#[allow(
    clippy::disallowed_methods,
    reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
)]
pub(crate) fn appraise<L: Layout>(p: &Policy<'_, L>, slot: L::Slot, base: i32) -> Option<i32> {
    let obs = p.obs;
    let o = obs.object(slot);
    let controller = obs.controller(slot);
    let name = |s: L::Slot| obs.card(s).map(|c| p.t.def(c).name);
    // Jace, Wielder of Mysteries on a short library is about to win: "If you would draw a
    // card while your library has no cards in it, you win the game instead."
    if name(slot) == Some(names::JACE_WIELDER_OF_MYSTERIES) && wins_by_decking(p, controller) {
        return Some(
            JACE_WINS
                + 6 * crate::bounded::quantity(vellum_engine::Number::to_i64(o.counters().loyalty)),
        );
    }
    if obs.derived(slot).types.intersects(Types::PLANESWALKER) {
        let loyalty = vellum_engine::Number::to_i64(o.counters().loyalty);
        // One within three of its ultimate is about to win the game.
        let ultimate = obs.card(slot).and_then(|c| {
            p.t.def(c)
                .face(o.face())
                .abilities
                .iter()
                .filter_map(|a| a.cost().loyalty_change())
                .min()
        });
        let near = ultimate.is_some_and(|u| u <= -6 && loyalty >= -i64::from(u) - 3);
        let total = i64::from(base / 2)
            .saturating_add(6i64.saturating_mul(loyalty))
            .saturating_add(if near { 40 } else { 0 });
        return Some(total.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32);
    }
    let neutralized = obs.battlefield().iter().any(|&a| {
        obs.object(a).attached_to() == Some(slot)
            && obs.controller(a) != controller
            && name(a) == Some(names::SWIFT_RECONFIGURATION)
    });
    if neutralized {
        return Some(5);
    }
    // Our Get Lost being aimed: destroying a Sphinx of False Conclusions only trades it for
    // its token copy (and gives its controller two Maps).
    if controller != p.me
        && returns_as_token(p, slot)
        && obs
            .stack()
            .last()
            .is_some_and(|e| e.controller() == p.me && p.t.def(e.card()).name == names::GET_LOST)
    {
        return Some(0);
    }
    // A creature whose enters-the-battlefield ability is spent is worth its body.
    if matches!(
        name(slot),
        Some(names::ELITE_SPELLBINDER | names::THUNDERTRAP_TRAINER | names::THIEVING_SKYDIVER)
    ) {
        return Some(
            base / 2
                + 3 * crate::bounded::quantity(vellum_engine::Number::to_i64(
                    obs.derived(slot).power,
                ))
                .max(0),
        );
    }
    // Jace, Vryn's Prodigy loots every turn and becomes a planeswalker.
    if name(slot) == Some(names::JACE_VRYNS_PRODIGY) && o.face() == FaceIx::FRONT {
        return Some(base + 20);
    }
    if name(slot) == Some(names::MANA_CRYPT) {
        let lands: u64 = obs
            .battlefield()
            .iter()
            .filter(|&&s| obs.controller(s) == controller)
            .filter(|&&s| obs.derived(s).types.intersects(Types::LAND))
            .map(|&s| obs.shown().multiplicity(s))
            .fold(0u64, u64::saturating_add);
        if lands >= 5 {
            return Some(10);
        }
    }
    None
}

/// Whether a library is short enough that `who`'s Jace, Wielder of Mysteries would win within
/// a few turns: their own, which its +1 draws from one a turn, its −8 seven and their draw
/// step one; or an opponent's, which its +1 mills two a turn.
fn wins_by_decking<L: Layout>(p: &Policy<'_, L>, who: Seat) -> bool {
    p.obs.library(who).len() <= JACE_LIBRARY
        || (p.obs.shown().opponents_of(who)).any(|o| p.obs.library(o).len() <= JACE_MILLS)
}

/// Whether a permanent dying comes back as a token copy of itself: a Sphinx of False
/// Conclusions that is not a token ("When this creature dies, if it isn't a token, create a
/// token that's a copy of it").
fn returns_as_token<L: Layout>(p: &Policy<'_, L>, slot: L::Slot) -> bool {
    p.obs
        .card(slot)
        .is_some_and(|c| p.t.def(c).name == names::SPHINX_OF_FALSE_CONCLUSIONS)
        && !p.obs.object(slot).is_token()
}

/// When a priority decision comes: what the expert may do then.
#[derive(Clone, PartialEq, Eq)]
enum Timing<L: Layout = Small> {
    /// Our main phase with an empty stack.
    Main { precombat: bool },
    /// Something is on the stack.
    Respond(StackEntry<L>),
    /// The opponent has declared attackers.
    TheirAttack,
    /// The opponent's end step.
    TheirEnd,
    /// Any other stop: pass.
    Other,
}

/// One decision's view, for the rules above.
struct Expert<'a, L: Layout> {
    p: Policy<'a, L>,
    /// [`Expert::lethal_blockers`], worked out once.
    lethal: OnceCell<Option<Vec<L::Slot>>>,
}

impl<'a, L: Layout> Expert<'a, L> {
    fn new(p: Policy<'a, L>) -> Expert<'a, L> {
        Expert {
            p,
            lethal: OnceCell::new(),
        }
    }
}

impl<L: Layout> Expert<'_, L> {
    fn obs(&self) -> Observation<'_, L> {
        self.p.obs
    }

    fn me(&self) -> Seat {
        self.p.me
    }

    /// The opponent who threatens most ([`crate::threat::leader`]): the only one in a game of
    /// two.
    fn opp(&self) -> Seat {
        self.p.leader()
    }

    /// Whose zone the card in `slot` is in: ours when it is in one of our zones, as a card in a
    /// shared library or graveyard is in both players', else the opponent's whose zone holds
    /// it, or else the opponent who threatens most.
    fn whose(&self, slot: L::Slot) -> Seat {
        let obs = self.obs();
        if obs.holds(self.me(), slot) {
            self.me()
        } else {
            match obs.shown().opponents_of(self.me()).sole() {
                Some(only) => only,
                None => (obs.shown().opponents_of(self.me()).in_seat_order())
                    .find(|&o| obs.holds(o, slot))
                    .unwrap_or_else(|| self.opp()),
            }
        }
    }

    /// What an object is worth, as the expert values permanents ([`appraise`]).
    fn value(&self, slot: L::Slot) -> i32 {
        self.p.value(slot)
    }

    fn timing(&self) -> Timing<L> {
        let obs = self.obs();
        if let Some(top) = obs.stack().last() {
            return Timing::Respond(top.clone());
        }
        let turn = obs.turn();
        let ours = turn.active() == self.me();
        match turn.step() {
            TurnStep::PrecombatMain if ours => Timing::Main { precombat: true },
            TurnStep::PostcombatMain if ours => Timing::Main { precombat: false },
            TurnStep::DeclareAttackers if !ours => Timing::TheirAttack,
            TurnStep::End if !ours => Timing::TheirEnd,
            _ => Timing::Other,
        }
    }

    /// The score of a priority action; passing is 0, and nothing scored 0 or less is done.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn action(&self, o: Opt<L>) -> i32 {
        let v = match self.timing() {
            Timing::Respond(top) => self.respond(&top, o),
            Timing::Main { precombat } => self.main(o, precombat),
            Timing::TheirAttack => self.their_attack(o),
            Timing::TheirEnd => self.their_end(o),
            Timing::Other => 0,
        };
        // Into a Mana Tithe we know they hold, keep a mana to pay for it.
        if v > 0
            && let Opt::Cast { slot, face, costs } = o
            && let Some(card) = self.obs().card(slot)
            && self.tithe_known()
            && !self.dying()
            && self.mana(self.opp()) >= 1
            && self.colors_up(self.opp()).0 >= 1
            && self.mana_after(self.p.t.def(card).face(face), costs) < 1
        {
            return 0;
        }
        v
    }
}

/// The damage `attackers`, by power and whether they fly, deal past `blockers`, by whether
/// each could block a flier: each blocker blocks the strongest attacker it can, fliers only
/// by fliers ([CR 702.9b](https://yawgatog.com/resources/magic-rules/#R7029b): "A creature
/// with flying can't be blocked except by creatures with flying and/or reach"), a ground
/// attacker by a blocker that could not block a flier when there is one.
fn through(mut attackers: Vec<(i64, bool, u64)>, mut blockers: Vec<(bool, u64)>) -> i64 {
    attackers.sort_unstable_by_key(|a| std::cmp::Reverse((a.0, a.1)));
    let mut through: i64 = 0;
    for (power, flying, mut atk_count) in attackers {
        while atk_count > 0 {
            let blocker = if flying {
                blockers.iter().position(|&(r, _)| r)
            } else {
                blockers
                    .iter()
                    .position(|&(r, _)| !r)
                    .or_else(|| blockers.iter().position(|&(r, _)| r))
            };
            if let Some(i) = blocker {
                let taken = atk_count.min(blockers[i].1);
                atk_count -= taken;
                blockers[i].1 -= taken;
                if blockers[i].1 == 0 {
                    blockers.swap_remove(i);
                }
            } else {
                let mult = i64::try_from(atk_count).unwrap_or(i64::MAX);
                through = through.saturating_add(power.saturating_mul(mult));
                break;
            }
        }
    }
    through
}
