//! The rollout policy (architecture §19.1, decision D21): one cheap, greedy answer to every
//! decision, from per-card values and simple combat rules. It makes no copies and looks
//! nothing ahead, and reads only an [`Observation`]. Wrapped as an agent it
//! is `greedy`; inside search it plays rollouts, answering mid-resolution questions inline
//! (§7.3).
//!
//! The rules, in brief:
//!
//! - Play a land first (the least valuable one), then cast or activate the most valuable
//!   option, or pass when nothing is worth anything.
//! - Stop drawing by choice once the library runs low ([`LIBRARY_LOW`]), unless an empty
//!   library wins instead.
//! - Aim harmful effects at the opponent's most valuable permanent or spell, and helpful ones
//!   at your own. A removal spell waits for a target worth [`REMOVAL_MIN`], a counterspell for
//!   a spell worth [`COUNTER_MIN`]; an overloaded one, for the opponent's permanents it hits
//!   to outweigh yours by as much.
//! - Attack with a creature when no untapped creature that could block it would kill it,
//!   at the opponent's most valuable planeswalker that the attackers declared so far leave
//!   alive, or at the player once they are at 6 life or less. With several defending
//!   players, at the one whose life the attackers could deal, else the one who threatens
//!   most ([`crate::threat::leader`]).
//! - Block when the blocker kills the attacker and survives, trades up, or survives; chump
//!   only when the unblocked damage would be lethal.
//! - Say yes to every "may" and every "unless pays"; keep the cards worth most, take the best
//!   a search finds, and scry to the bottom only the cards not worth drawing.
//! - Change a word in the text of your own object to the one whose permanents both players
//!   control most, and in the opponent's to the one with the fewest. Name the card known to be
//!   on top of the library, else the one its deck list has most copies of left.

mod anchor;
mod attach;
mod catalog;
mod copied;
mod costs;
mod counters;
mod damage_order;
mod decide;
mod dice;
mod dungeon;
mod learn;
mod pawprints;
pub(crate) mod play;
mod policy;
mod proliferate;
mod reads;
mod ring;
mod sacrifices;
mod scores;
mod softmax;
mod targets;

use crate::bounded::Quantity as _;
use std::cell::Cell;

use vellum_engine::card::{Place, Purpose};
use vellum_engine::layout::Queue;
use vellum_engine::state::Pending;
use vellum_engine::{
    Candidates, Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt, Seat, Small,
    UnsignedNumber as _, Zone,
};

use crate::values::{CardValues, Knowledge};
use catalog::Catalog;
use reads::{converge_x, exert_worth, miracle_castable};
use scores::ScoreList;
pub use softmax::Softmax;

pub use play::{Inline, rollout, rollout_to, soft_rollout, soft_rollout_after, soft_rollout_to};
pub(crate) use play::{RolloutEnd, soft_rollout_after_within, soft_rollout_within};
pub(crate) use policy::Policy;
pub(crate) use policy::sides::hostile;

/// The least value of a permanent worth a removal spell or ability.
pub const REMOVAL_MIN: i32 = 25;

/// The least value of a spell worth countering.
pub const COUNTER_MIN: i32 = 40;

/// The least a card on top of the library must be worth in hand to stay there.
const DRAW_MIN: i32 = 30;

/// The most cards a library may hold for its owner to stop drawing by choice.
const LIBRARY_LOW: usize = 10;

/// The most a land on the battlefield is worth.
const LAND_MAX: i32 = 15;

/// The value and targeting constants the fitter can vary.
#[derive(Clone, Copy, Debug)]
pub struct PolicyWeights {
    pub removal_min: i32,
    pub counter_min: i32,
    pub land_max: i32,
    pub power: i32,
    pub loyalty: i32,
}

impl PolicyWeights {
    pub const TUNED: Self = Self {
        removal_min: REMOVAL_MIN,
        counter_min: COUNTER_MIN,
        land_max: LAND_MAX,
        power: 3,
        loyalty: 4,
    };
}

/// Optional rules for the rollout policy, each off by default.
// Independent switches by design, each set or not by a family option or a greedy variant.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rules {
    pub hold: bool,
    pub waste: bool,
    /// Appraise alternate-win threats in the combat planner.
    pub walker: bool,
    /// Play toward the table's win goals ([`GameTable::relevance`]): never cast a spell that
    /// empties its caster's library ([`crate::CardInfo::empties_own`]), whose payoff a
    /// rollout cannot plan, pick the cards most relevant to a win when a search reaches
    /// beyond the library, and count a spell that wins or empties its caster's library as
    /// worth countering. Keep a pile spell and its mana in the opening hand,
    /// and save an enters trigger that wins on library size for a short library.
    pub goals: bool,
}

impl Rules {
    /// Whether the policy never casts the card `info` describes: a card the overlay rules
    /// out ([`crate::CardInfo::never_cast`]), or with [`Rules::goals`] a spell that empties
    /// its caster's library.
    pub(crate) fn never_casts(self, info: crate::CardInfo) -> bool {
        info.never_cast || (self.goals && info.empties_own)
    }
}

/// The rollout policy for one game: its per-card values and rules. Stateless between
/// decisions, so one policy serves both seats, every determinization and every thread.
#[derive(Clone, Debug)]
pub struct RolloutPolicy {
    values: CardValues,
    rules: Rules,
    weights: PolicyWeights,
    /// The shortcut entries the game's decklists can run ([`GameTable::shortcuts`]).
    shortcuts: Vec<&'static vellum_engine::card::ShortcutDef>,
}

/// One candidate of a decision, objects and options alike.
#[derive(Clone, Copy)]
pub(crate) enum Candidate<L: Layout = Small> {
    Object(L::Slot),
    Option(Opt<L>),
}

impl<L: Layout> Candidate<L> {
    pub(crate) fn option(self) -> Option<Opt<L>> {
        match self {
            Candidate::Option(o) => Some(o),
            Candidate::Object(_) => None,
        }
    }

    pub(crate) fn object(self) -> Option<L::Slot> {
        match self {
            Candidate::Object(slot) | Candidate::Option(Opt::Object(slot)) => Some(slot),
            Candidate::Option(_) => None,
        }
    }
}

impl RolloutPolicy {
    pub fn new(t: &GameTable) -> RolloutPolicy {
        Self::with(t, Knowledge::Tuned)
    }

    /// The policy with the card values of tier `knowledge`.
    pub fn with(t: &GameTable, knowledge: Knowledge) -> RolloutPolicy {
        Self::with_rules(t, knowledge, Rules::default())
    }

    /// The policy with the card values of tier `knowledge` and the given optional rules.
    pub fn with_rules(t: &GameTable, knowledge: Knowledge, rules: Rules) -> RolloutPolicy {
        RolloutPolicy {
            values: CardValues::with(t, knowledge),
            rules,
            weights: if knowledge == Knowledge::Fitted {
                crate::overlay::fitted::WEIGHTS
            } else {
                PolicyWeights::TUNED
            },
            shortcuts: t.shortcuts().collect(),
        }
    }

    /// Scores decisions using the tuned overlay's flags and candidate fit values.
    pub fn with_fit(
        t: &GameTable,
        rules: Rules,
        weights: PolicyWeights,
        overrides: &[(&str, i16)],
    ) -> Self {
        Self {
            values: CardValues::with_overrides(t, Knowledge::Tuned, overrides),
            rules,
            weights,
            shortcuts: t.shortcuts().collect(),
        }
    }

    pub(super) fn appraises_walkers(&self) -> bool {
        self.rules.walker
    }

    /// Its card values.
    pub fn values(&self) -> &CardValues {
        &self.values
    }

    /// The optional rules this policy plays by.
    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// The rules' view of one decision of `me`'s, for agents that build on them: with
    /// `expert`, valuing permanents as the expert does.
    pub(crate) fn view<'a, L: Layout>(
        &'a self,
        t: &'a GameTable,
        obs: Observation<'a, L>,
        me: Seat,
        expert: bool,
    ) -> Policy<'a, L> {
        Policy {
            values: &self.values,
            t,
            obs,
            me,
            friends: obs.shown().team(me),
            expert,
            rules: self.rules,
            weights: self.weights,
            may_draw: Cell::new(None),
        }
    }

    /// The policy's answer to `d`, seen by `d.decider` in `obs`. A decider who is not the
    /// player the decision belongs to, controlling them this turn, gets the answer the policy
    /// ranks lowest for that player ([`RolloutPolicy::worst`]).
    pub fn choose<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Choice {
        self.decide(t, obs, d, false)
    }

    /// Each candidate's greedy score in decision order. `None` ranks below any score.
    /// When the policy picks an answer directly, only the chosen candidate scores 1.
    pub fn scores<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Vec<Option<i32>> {
        let mut scores = ScoreList::new();
        self.decide_by(t, obs, d, false, &mut Pick::Scores(&mut scores));
        scores.as_slice().to_vec()
    }

    /// The candidate of `d` the policy ranks lowest for `d.player`, the first of equals,
    /// which a player controlling them answers with ([CR 724.5]: the controller "makes all
    /// choices and decisions the controlled player is allowed to make"): legal, and with no
    /// claim to strength. A candidate the policy scores `None` is chosen only if all are.
    /// Out of line, so a game no player controls pays for the test alone.
    ///
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    #[cold]
    #[inline(never)]
    fn worst<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        expert: bool,
    ) -> Choice {
        let mut scores = ScoreList::new();
        self.decide_by(t, obs, d, expert, &mut Pick::Scores(&mut scores));
        let mut bottom = (0, i32::MAX);
        for (i, &s) in scores.as_slice().iter().enumerate() {
            if let Some(s) = s
                && s < bottom.1
            {
                bottom = (i, s);
            }
        }
        Choice::at(bottom.0)
    }

    /// The policy's answer to `d` without its shortcut rule, as the opponents block in the
    /// attack that follows a shortcut's trial run: that rule's own trials would play shortcuts
    /// within the trial.
    pub(crate) fn decide_plain<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> Choice {
        if d.decider != d.player {
            return self.worst(t, obs, d, false);
        }
        self.decide_rules(t, obs, d, false, &mut Pick::Best)
    }

    /// The policy's answer to `d`, with `expert`, valuing permanents as the expert does.
    pub(crate) fn decide<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        expert: bool,
    ) -> Choice {
        self.decide_by(t, obs, d, expert, &mut Pick::Best)
    }

    /// The policy's answer to `d` as a search's rollout plays it: each candidate drawn with
    /// a weight of exp(score / temperature) ([`Softmax`]) wherever the rules score candidates
    /// by value, so that two rollouts from one position need not play the same game.
    pub fn choose_soft<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        soft: &mut Softmax<'_>,
    ) -> Choice {
        self.decide_by(t, obs, d, false, &mut Pick::Soft(soft))
    }
}

/// The candidate with the highest score, the first of equals. A candidate scored `None` is
/// never chosen over one with a score; when none has one, the first is.
pub(crate) fn best<L: Layout>(
    d: &Decision<L>,
    mut score: impl FnMut(Candidate<L>) -> Option<i32>,
) -> Choice {
    best_of(d, &mut score)
}

/// [`best`], compiled once for each layout and not for each of its many callers' closures.
fn best_of<L: Layout>(
    d: &Decision<L>,
    score: &mut dyn FnMut(Candidate<L>) -> Option<i32>,
) -> Choice {
    let mut top = (0, i32::MIN);
    let mut consider = |i: usize, c: Candidate<L>| {
        if let Some(s) = score(c)
            && s > top.1
        {
            top = (i, s);
        }
    };
    for_each(d, &mut consider);
    Choice::at(top.0)
}

/// How a decision's scores become a choice.
enum Pick<'s, 'r> {
    /// The highest score, the first of equals ([`best`]).
    Best,
    /// A draw by the scores ([`Softmax`]).
    Soft(&'s mut Softmax<'r>),
    /// Collects the greedy scores in candidate order.
    Scores(&'s mut ScoreList),
}

/// Score for a keep-or-mulligan option: keep when the policy keeps, otherwise prefer a free
/// mulligan, and then a card that replaces the hand for no card fewer, over a regular one whenever
/// they are offered.
fn mulligan_score<L: Layout>(keep: bool, option: Option<Opt<L>>) -> i32 {
    match option {
        Some(Opt::Keep) if keep => 2,
        Some(Opt::FreeMulligan) if !keep => 3,
        Some(Opt::Object(_)) if !keep => 2,
        Some(Opt::Mulligan) if !keep => 1,
        _ => 0,
    }
}

/// Finding the first card ends the casting window during a search, so cast a worthwhile spell
/// from the library before taking a found card.
fn search_cast<L: Layout>(
    p: &Policy<'_, L>,
    slot: L::Slot,
    face: vellum_engine::card::FaceIx,
    costs: vellum_engine::card::Castings,
) -> i32 {
    let v = p.cast(slot, face, costs);
    if v > 0 { 1000 + v } else { 0 }
}

/// Of a search whose candidates are not all in a library, the first candidate in a library in
/// the decision's order, or the first candidate when none is in one. `None` for a search of a
/// library alone, which the policy scores as any other. It reads only which zone each candidate
/// is in, which the deciding player sees. A candidate's depth in its library would tell the
/// library's hidden order, which matters when this policy plays the true game (`GreedyAgent`).
fn beyond_library<L: Layout>(obs: Observation<'_, L>, d: &Decision<L>) -> Option<Choice> {
    let mut beyond = false;
    let mut first: Option<usize> = None;
    for_each(d, &mut |i, c| {
        let Some(slot) = c.object() else {
            return;
        };
        if obs.object(slot).zone() != Zone::Library {
            beyond = true;
        } else if first.is_none() {
            first = Some(i);
        }
    });
    beyond.then(|| Choice::at(first.unwrap_or(0)))
}

/// Whether `slot` is a creature token `me` controls with power 1 or less, the only permanent
/// a rollout gives up to an optional sacrifice.
fn small_token<L: Layout>(obs: Observation<'_, L>, me: Seat, slot: L::Slot) -> bool {
    let derived = obs.derived(slot);
    obs.object(slot).is_token()
        && obs.controller(slot) == me
        && derived.types.contains(vellum_engine::card::Types::CREATURE)
        && { derived.power }.quantity_i64() <= 1
}

/// A [`DecisionKind::ChooseUpTo`] candidate's score, or none when it is not worth taking.
/// Take the best cards a search finds or a library choice offers for the hand. A scry
/// sends cards to the bottom when they are not worth drawing. Every action from an opening
/// hand is taken (see CR 103.6). Other choices, such as lands to untap, rank candidates by
/// their value. With waste, decline to help an opponent's permanent.
fn up_to<L: Layout>(
    p: &Policy<'_, L>,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    slot: L::Slot,
) -> Option<i32> {
    let zone = obs.object(slot).zone();
    // Every action from an opening hand is taken: each card scores above the end.
    if d.prompt.purpose == Purpose::OpeningHand {
        return Some(1);
    }
    if d.prompt.purpose.is_search() {
        Some(1 + p.in_hand(slot).max(0))
    } else if zone == Zone::Library {
        let value = p.in_hand(slot);
        Some(match d.prompt.places[0] {
            Place::Hand => 1 + value.max(0),
            // Cards exiled by card type, to be cast or put into the hand afterwards.
            Place::Exile if d.prompt.purpose.takes_by_type() => 1 + value.max(0),
            // A fateseal sends an opponent's cards to the bottom when they are worth drawing.
            _ if d.prompt.purpose == Purpose::Scry && !p.in_our_zone(slot) => value - DRAW_MIN,
            _ => DRAW_MIN - value,
        })
    } else if p.rules.waste && zone == Zone::Battlefield && !p.ours(slot) {
        None
    } else if matches!(
        d.prompt.purpose,
        Purpose::ExileCost | Purpose::ExileOtherCost
    ) {
        if !matches!(obs.shown().pending(), Pending::Casting(_)) {
            // "As Mimeoplasm enters, exile up to X creature cards from your graveyard": each
            // card is worth the counters it brings, the best first.
            return Some(1 + p.in_hand(slot).max(0));
        }
        // Cards exiled for "any number of cards with N card types among them": until there are
        // enough, the least valuable card that adds a type; then the end, which scores 0, so
        // nothing more is exiled than the cost needs.
        Some(-1 - p.in_hand(slot).max(0))
    } else if d.prompt.purpose == Purpose::RemoveCountersAmong && d.prompt.count == 1 {
        // "Unless you remove a counter from a permanent you control": keeping what a no would
        // take is worth a counter, so any permanent scores above the end, and the least
        // valuable highest.
        Some(KEEPING - p.value(slot))
    } else if d.prompt.purpose == Purpose::Replace && zone == Zone::Battlefield {
        // A permanent offered to replace the start of a turn, as Time Vault's untap, costs the
        // whole turn it skips, and its untap waits for the next turn that begins: take the
        // turn. Two players who each skip a turn this way would otherwise skip every turn
        // after it, the untaps waiting for a turn that never begins.
        None
    } else {
        Some(p.value(slot))
    }
}

/// Above the value of any permanent ([`up_to`]).
const KEEPING: i32 = 1 << 20;

impl Pick<'_, '_> {
    fn choose<L: Layout>(
        &mut self,
        d: &Decision<L>,
        mut score: impl FnMut(Candidate<L>) -> Option<i32>,
    ) -> Choice {
        match self {
            Pick::Best => best_of(d, &mut score),
            Pick::Soft(soft) => soft.choose(d, &mut score),
            Pick::Scores(scores) => best_of(d, &mut |candidate| {
                let value = score(candidate);
                scores.push(value);
                value
            }),
        }
    }

    fn fixed<L: Layout>(&mut self, d: &Decision<L>, choice: Choice) -> Choice {
        if let Pick::Scores(scores) = self {
            for i in 0..d.len() {
                scores.push(Some(i32::from(i == usize::from(choice.index()))));
            }
        }
        choice
    }

    pub(super) fn choose_fixed<L: Layout>(
        &mut self,
        d: &Decision<L>,
        score: impl FnMut(Candidate<L>) -> Option<i32>,
    ) -> Choice {
        self.fixed(d, best(d, score))
    }
}

/// Calls `f` with each candidate of `d` and its index. Takes a `dyn` closure, since the policy
/// scores candidates in over a hundred places and would compile these four loops for each.
fn for_each<L: Layout>(d: &Decision<L>, f: &mut dyn FnMut(usize, Candidate<L>)) {
    match &d.candidates {
        Candidates::Objects(_) => (d.object_candidates())
            .enumerate()
            .for_each(|(i, slot)| f(i, Candidate::Object(slot))),
        Candidates::Options(o) => o
            .iter()
            .enumerate()
            .for_each(|(i, &opt)| f(i, Candidate::Option(opt))),
        Candidates::NumberRange(_) => d
            .candidates
            .options()
            .enumerate()
            .for_each(|(i, opt)| f(i, Candidate::Option(opt))),
        Candidates::Catalog(p) => p
            .numbers()
            .enumerate()
            .for_each(|(i, n)| f(i, Candidate::Option(Opt::numbered(n)))),
    }
}
