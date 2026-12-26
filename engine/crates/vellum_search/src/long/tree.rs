//! One search tree: its nodes, how an iteration descends, expands and scores it, and how a
//! decision's actions are keyed so that the same action in two worlds is one child.

use super::family::Family;
use super::score::{Scoring, engine_steps, value};
use super::trace::{Charges, Phases, Trace};
use super::{EXPLORATION, NONE, prior, wide};
use crate::Sight;
use crate::combat;
use crate::eval::Values;
use crate::mcts::smart;
use crate::rollout::RolloutPolicy;
use crate::trees::{advance_fixed_world, chance_seeds, deal, visit};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use vellum_engine::card::Purpose;
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Bitboard, Candidates, Choice, Decision, DecisionKind, GameTable, Layout, Observation, Opt,
    Replay, Scratch, Seat, SlotId, State, Step, Zone, apply, next, observe,
};

/// The key of the one child of a throw's question ([`crate::throws`]) below the root.
const THROWN: u64 = 0;

/// One node: an action, by its key, and the games through it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub(super) visits: u32,
    /// The times its parent was visited with this action available.
    pub(super) avail: u32,
    /// The sum of the rewards of the games through it, for `mover`.
    pub(super) reward: f64,
    pub(super) key: u64,
    /// The player whose action this is.
    mover: Seat,
    pub(super) first: u32,
    sibling: u32,
}

impl Node {
    pub(super) fn new(key: u64, mover: Seat) -> Self {
        Node {
            visits: 0,
            avail: 0,
            reward: 0.0,
            key,
            mover,
            first: NONE,
            sibling: NONE,
        }
    }
}

/// One tree.
#[derive(Debug)]
pub(super) struct Tree<L: Layout> {
    pub(super) nodes: Vec<Node>,
    pub(super) root: u32,
    /// The root decision.
    pub(super) decision: Decision<L>,
    /// Each root candidate's key.
    pub(super) root_keys: Vec<u64>,
    /// A fixed world's state at the root; for a resampling tree, the true state, which each
    /// iteration deals a world from as `sight` allows.
    pub(super) state: State<L>,
    pub(super) viewer: Seat,
    pub(super) family: Family,
    pub(super) resample: bool,
    /// The slots the searcher knew at the first root, whose options key by slot.
    pub(super) known: Bitboard<L::Slot>,
    pub(super) rng: SplitMix64,
    chance: SplitMix64,
    pub(super) x: Scratch<L>,
    /// Engine steps and iterations over the tree's life.
    pub(super) work: u64,
    pub(super) iterations: u64,
    /// Steps charged beyond the scratch's counts: worlds, evaluations and iterations.
    pub(super) extra: Charges,
    /// The tree's phases when the decision it now roots began: none for a new tree, and
    /// those of the decisions before for one moved down to a child.
    pub(super) begun: Phases,
    /// While an anchored search checks its choice, the two root candidates it plays.
    pub(super) allowed: Option<[usize; 2]>,
    /// The turn its first root was asked in, from which a finished game's turns count.
    pub(super) origin: u16,
    /// Optional diagnostic counts of the decisions seen in the iteration's actual world.
    pub(super) trace: Option<Box<Trace<L>>>,
    /// The most steps one of its rollouts takes before the position is evaluated instead
    /// ([`ROLLOUT_FLOOR`]).
    pub(super) rollout_cap: u64,
    /// Absolute step limit for this response, including the pilot, if any.
    pub(super) response_end: Option<u64>,
}

impl<L: Layout> Tree<L> {
    pub(super) fn new(
        t: &GameTable,
        family: Family,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        known: Bitboard<L::Slot>,
        resample: bool,
        seed: u64,
    ) -> Self {
        let mut rng = SplitMix64::new(seed);
        let truth = obs.unmasked_root().clone();
        let mut tree = Tree {
            nodes: vec![Node::new(0, d.decider)],
            root: 0,
            decision: d.clone(),
            root_keys: Vec::new(),
            state: truth,
            viewer: d.decider,
            family,
            resample,
            known,
            rng: SplitMix64::new(0),
            chance: chance_seeds(seed),
            x: Scratch::unchecked(),
            work: 0,
            iterations: 0,
            extra: Charges::default(),
            begun: Phases::default(),
            allowed: None,
            origin: 0,
            trace: None,
            rollout_cap: u64::MAX,
            response_end: None,
        };
        tree.origin = tree.state.elapsed_turns();
        if !resample {
            tree.state = tree.deal(t, &mut rng);
            tree.extra.world();
        }
        tree.rng = rng;
        tree.root_keys = tree.root_keys(t, d);
        tree
    }

    /// A world for an iteration: from the true root, what the sight keeps and the rest dealt.
    pub(super) fn deal(&self, t: &GameTable, rng: &mut SplitMix64) -> State<L> {
        let obs = Observation::new(&self.state, self.viewer);
        deal(t, self.family.sight, obs, rng)
    }

    /// The steps spent over the tree's life.
    pub(super) fn spent(&self) -> u64 {
        engine_steps(&self.x) + self.extra.steps()
    }

    /// The steps spent over the tree's life, by phase.
    pub(super) fn phases(&self) -> Phases {
        self.extra.phases(engine_steps(&self.x))
    }

    /// Root visits: those of the root's children available to its decision.
    pub(super) fn visits(&self) -> u32 {
        self.root_children()
            .into_iter()
            .flatten()
            .map(|n| self.nodes[n as usize].visits)
            .sum()
    }

    /// Mean steps an iteration has cost over the tree's life, at least one.
    pub(super) fn cost(&self) -> u64 {
        if self.iterations == 0 {
            1
        } else {
            self.work.div_ceil(self.iterations).max(1)
        }
    }

    /// The root's child for each candidate of its decision, if it has one.
    pub(super) fn root_children(&self) -> Vec<Option<u32>> {
        self.root_keys
            .iter()
            .map(|&k| self.child(self.root, k))
            .collect()
    }

    pub(super) fn child(&self, node: u32, key: u64) -> Option<u32> {
        let mut c = self.nodes[node as usize].first;
        while c != NONE {
            if self.nodes[c as usize].key == key {
                return Some(c);
            }
            c = self.nodes[c as usize].sibling;
        }
        None
    }

    /// Whether the root's child for `c` has children of its own, so it can root a search.
    pub(super) fn expanded(&self, c: Choice) -> bool {
        self.child(self.root, self.root_keys[usize::from(c.index())])
            .is_some_and(|n| self.nodes[n as usize].first != NONE)
    }

    /// Moves the root down to its child for `c`, if `d` may follow it.
    pub(super) fn descend(
        &mut self,
        t: &GameTable,
        c: Choice,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> bool {
        let Some(child) = self.child(self.root, self.root_keys[usize::from(c.index())]) else {
            return false;
        };
        if self.resample {
            // Only a question that follows the choice within its own action (a spell's
            // targets, its payment) keeps the tree: before a priority decision the opponent
            // may have had one of their own, which a resampling tree cannot rule out without
            // reading what they hold.
            if d.kind == DecisionKind::Priority {
                return false;
            }
            self.state = obs.unmasked_root().clone();
        } else {
            let Some(s) = advance_fixed_world(&self.state, t, &mut self.x, c, obs, d) else {
                return false;
            };
            if !self.keeps_to(&s, obs.unmasked_root()) {
                return false;
            }
            self.state = s;
        }
        self.root = child;
        self.decision = d.clone();
        self.root_keys = self.root_keys(t, d);
        self.work = self.spent();
        self.begun = self.phases();
        true
    }

    /// Whether fixed world `s`, played on to the truth's decision, still holds what the sight
    /// takes from the truth: the order of each library, which is public, and the cards the
    /// sight shows, every one for an omniscient world and those in hand for one that sees
    /// hands. The viewer's own view does not tell: a library shuffled on the way
    /// ([CR 701.24a](https://yawgatog.com/resources/magic-rules/#R70124a): "To shuffle a
    /// library or a face-down pile of cards, randomize the cards within it so that no player
    /// knows their order.") is shuffled by the world's random streams, not the game's, and a
    /// card the viewer does not know may land anywhere.
    fn keeps_to(&self, s: &State<L>, truth: &State<L>) -> bool {
        let shown = |slot: L::Slot| match self.family.sight {
            Sight::Hidden => false,
            Sight::Hands => truth.object(slot).zone() == Zone::Hand,
            Sight::Omniscient => true,
        };
        s.zone_owners(Zone::Library)
            .in_seat_order()
            .all(|p| s.library(p) == truth.library(p))
            && L::Slot::all()
                .all(|slot| !shown(slot) || s.card_behind(slot) == truth.card_behind(slot))
    }

    /// The keys of root decision `d`'s candidates, read in a world: the fixed one, or one
    /// dealt for the purpose, so that no key is read off the true state.
    pub(super) fn root_keys(&self, t: &GameTable, d: &Decision<L>) -> Vec<u64> {
        if self.resample {
            let world = self.deal(t, &mut self.rng.clone());
            keys(&world, d, self.known, self.viewer)
        } else {
            keys(&self.state, d, self.known, self.viewer)
        }
    }

    /// Grows the tree until its work reaches `target`.
    pub(super) fn grow_to(&mut self, t: &GameTable, policy: &RolloutPolicy, target: u64) {
        self.grow_until(t, policy, target, &|| false);
    }

    /// Grows the tree until its work reaches `target` or the search is asked to stop
    /// ([`crate::stop`]), and returns `true`, or until `held()` between iterations, and returns
    /// `false`.
    pub(super) fn grow_until(
        &mut self,
        t: &GameTable,
        policy: &RolloutPolicy,
        target: u64,
        held: &dyn Fn() -> bool,
    ) -> bool {
        let target = self.response_end.map_or(target, |end| end.min(target));
        while self.work < target {
            if crate::stop::ended() {
                return true;
            }
            if held() {
                return false;
            }
            self.iterate(t, policy);
            self.iterations += 1;
            self.work = self.spent();
            crate::mcts::count_rollout();
        }
        true
    }

    /// Each iteration samples a world, walks to an unplayed action available in that world,
    /// scores its leaf, and records the score at every node along the way.
    fn iterate(&mut self, t: &GameTable, policy: &RolloutPolicy) {
        let (mut s, world) = if self.resample {
            let world = wide::World::Resample(self.rng);
            let mut rng = self.rng;
            let s = self.deal(t, &mut rng);
            self.rng = rng;
            self.extra.world();
            (s, world)
        } else {
            let seed = self.chance.next_u64();
            (visit(&self.state, seed), wide::World::Fixed(seed))
        };
        let mut again = wide::Again::new(world);
        self.x.counts.copied();
        self.extra.iteration();
        let mut path: [u32; 256] = [0; 256];
        let mut depth = 0;
        let mut node = self.root;
        let mut d = self.decision.clone();
        let root_turn = self.state.elapsed_turns();
        // Each seat's combat plan, by seat index.
        let mut plans: [combat::Plan<L>; Seat::MAX] = Default::default();
        let value = loop {
            let at_root = node == self.root;
            let keys = if at_root {
                std::mem::take(&mut self.root_keys)
            } else {
                keys(&s, &d, self.known, self.viewer)
            };
            let combat_only = !at_root
                && self.family.options.combat
                && combat::handles(d.kind)
                && s.elapsed_turns() == root_turn;
            let policy_only = !at_root && self.family.options.mid && answered_by_policy(&d);
            let throw = self.throw(node, t, policy, &s, &d, &keys);
            let (child, choice) = if let Some(thrown) = throw {
                thrown
            } else if combat_only {
                let c = combat::Sim::<_, combat::General>::new(
                    t,
                    policy,
                    &mut self.x,
                    d.decider,
                    &mut plans[d.decider.index()],
                )
                .choose(&s, &d);
                (self.only(node, keys[usize::from(c.index())], d.decider), c)
            } else if policy_only {
                let c = policy.choose(t, Observation::new(&s, d.decider), &d);
                policy.charge_shortcuts(&mut self.x);
                (self.only(node, keys[usize::from(c.index())], d.decider), c)
            } else {
                self.select(node, &keys, d.decider, |x| {
                    policy.scores(t, observe(&s, t, x, d.decider), &d)
                })
            };
            if at_root {
                self.root_keys = keys;
            }
            if let Some(trace) = self.trace.as_mut() {
                if at_root {
                    trace.enter(choice);
                } else {
                    let answered = policy_only || combat_only || throw.is_some();
                    trace.advance(t, &s, &d, choice, answered);
                }
            }
            path[depth] = child;
            again.choices[depth] = choice;
            depth += 1;
            apply(&mut s, t, &mut self.x, &mut Replay, choice);
            if at_root {
                smart(&mut s);
            }
            if self.nodes[child as usize].visits == 0 || depth == path.len() {
                again.leaf = Some(self.rng);
                s.reseed(self.rng.next_u64());
                break self.leaf(&mut s, t, policy);
            }
            match next(&mut s, t, &mut self.x, &mut Replay) {
                Step::Over(outcome) => {
                    let bonus = self.family.options.bonus;
                    break value(outcome, s.players(), self.turns(&s), bonus);
                }
                Step::Decide(below) => {
                    d = below;
                    node = child;
                }
            }
        };
        let values = self.unless_wide(t, policy, &s, &again, depth, value);
        if let Some(trace) = self.trace.as_mut() {
            trace.score(values[self.decision.decider.index()]);
        }
        // Max-n: each node adds the value of the player who moves there.
        for &n in &path[..depth] {
            let n = &mut self.nodes[n as usize];
            n.visits += 1;
            n.reward += values[n.mover.index()];
        }
    }

    /// The answer to `d`, asked at `node`, if it is where to throw a card, and its child. It is
    /// worked out and never searched ([`crate::throws`]), so the question has one child below
    /// the root whatever the answer, which depends on what earlier random events left in play.
    fn throw(
        &mut self,
        node: u32,
        t: &GameTable,
        policy: &RolloutPolicy,
        s: &State<L>,
        d: &Decision<L>,
        keys: &[u64],
    ) -> Option<(u32, Choice)> {
        let x = &mut self.x;
        let c = crate::throws::answer(policy, t, d, || observe(s, t, x, d.decider))?;
        let key = if node == self.root {
            keys[usize::from(c.index())]
        } else {
            THROWN
        };
        Some((self.only(node, key, d.decider), c))
    }

    /// The child of `node` to play next among the actions `keys` names, adding any it lacks
    /// and counting each as available. Try an unplayed action first, by greedy score with
    /// `order` and at random otherwise. Once all have played, use the highest UCB1 bound for
    /// `mover` over its availability, breaking ties at random. With `prior`, policy scores
    /// set the order of first visits and weight the exploration bonus thereafter.
    fn select(
        &mut self,
        node: u32,
        keys: &[u64],
        mover: Seat,
        scores: impl FnOnce(&mut Scratch<L>) -> Vec<Option<i32>>,
    ) -> (u32, Choice) {
        let allowed = self.allowed.filter(|_| node == self.root);
        let pair_keys;
        let keys = if let Some(pair) = allowed {
            pair_keys = pair.map(|i| keys[i]);
            &pair_keys
        } else {
            keys
        };
        let candidate_index = |i| allowed.map_or(i, |pair| pair[i]);
        let mut children = Vec::with_capacity(keys.len());
        for &k in keys {
            children.push(self.only(node, k, mover));
        }
        if self.family.options.prior {
            let scores = scores(&mut self.x);
            let i = prior::pick(&self.nodes, &children, |i| scores[candidate_index(i)]);
            return (children[i], Choice::at(candidate_index(i)));
        }
        let unplayed = || {
            children
                .iter()
                .enumerate()
                .filter(|&(_, &c)| self.nodes[c as usize].visits == 0)
        };
        let fresh = unplayed().count() as u64;
        if fresh > 0 {
            let (i, &c) = if self.family.options.order {
                let scores = scores(&mut self.x);
                unplayed().max_by_key(|&(i, _)| {
                    let i = candidate_index(i);
                    (scores[i], std::cmp::Reverse(i))
                })
            } else {
                let pick = self.rng.below(fresh) as usize;
                unplayed().nth(pick)
            }
            .expect("a fresh child");
            return (c, Choice::at(candidate_index(i)));
        }
        // Equal bounds are broken at random: by index, the first candidate (passing, in a
        // priority decision) would take every tie, and with flat rewards the root's visits
        // would fall away from it candidate by candidate.
        let mut best = (0, f64::NEG_INFINITY);
        let mut equal = 0;
        for (i, &c) in children.iter().enumerate() {
            let n = &self.nodes[c as usize];
            let visits = f64::from(n.visits);
            let bound = n.reward / visits
                + EXPLORATION * (crate::portable::ln(f64::from(n.avail)) / visits).sqrt();
            match bound.total_cmp(&best.1) {
                std::cmp::Ordering::Greater => {
                    best = (i, bound);
                    equal = 1;
                }
                std::cmp::Ordering::Equal => {
                    equal += 1;
                    if self.rng.below(equal) == 0 {
                        best.0 = i;
                    }
                }
                std::cmp::Ordering::Less => {}
            }
        }
        (children[best.0], Choice::at(candidate_index(best.0)))
    }

    /// The child of `node` for the action `key`, added if it lacks one, counted as available.
    pub(super) fn only(&mut self, node: u32, key: u64, mover: Seat) -> u32 {
        let c = if let Some(c) = self.child(node, key) {
            c
        } else {
            let c = self.nodes.len() as u32;
            let mut n = Node::new(key, mover);
            n.sibling = self.nodes[node as usize].first;
            self.nodes.push(n);
            self.nodes[node as usize].first = c;
            c
        };
        self.nodes[c as usize].avail += 1;
        c
    }

    /// Charge the walk to the leaf as well as the steps of a widened replay
    /// that have not yet been transferred to this tree's scratch.
    pub(super) fn rollout_room(&self, replay: u64) -> u64 {
        self.response_end.map_or(self.rollout_cap, |end| {
            end.saturating_sub(self.spent())
                .saturating_sub(replay)
                .min(self.rollout_cap)
        })
    }

    /// A new node's score for each player, from `s` just after its action.
    pub(super) fn leaf(
        &mut self,
        s: &mut State<L>,
        t: &GameTable,
        policy: &RolloutPolicy,
    ) -> Values {
        let at = Scoring {
            leaf: self.family.leaf,
            bonus: self.family.options.bonus,
            origin: self.origin,
            cap: self.rollout_room(0),
            extra: &mut self.extra,
        };
        at.score(s, t, &mut self.x, policy, &mut self.rng)
    }

    /// The turns from the tree's first root to `s`.
    pub(super) fn turns(&self, s: &State<L>) -> u16 {
        s.elapsed_turns().saturating_sub(self.origin)
    }
}

/// Whether a family with [`Options::mid`] lets greedy answer decisions of `kind` below the
/// root. Those asked while casting or activating
/// ([CR 601.2](https://yawgatog.com/resources/magic-rules/#R6012): "To cast a spell is to
/// take it from where it is ... put it on the stack, and pay its costs"), while resolving
/// ([CR 608.2](https://yawgatog.com/resources/magic-rules/#R6082)), and the small
/// bookkeeping choices like them, are: as tree nodes, each child tried once in random order
/// and averaged, they price the option before them as if they were answered at random.
/// Turns, priority and combat stay the tree's: they are the choices it searches for. Every
/// kind is named, so a new one must be decided here. The card a mulligan puts on the bottom
/// stays the tree's too, with the keep it follows.
pub(super) fn answered_by_policy<L: Layout>(d: &Decision<L>) -> bool {
    match d.kind {
        DecisionKind::Target
        | DecisionKind::TargetCount
        | DecisionKind::X
        | DecisionKind::PaymentPlan
        | DecisionKind::ManaPayment
        | DecisionKind::CastOffer
        | DecisionKind::YesNo
        | DecisionKind::ChooseUpTo
        // Discarding to hand size, the legend to keep and a land's life payment, among the
        // kinds here, and the order of one's own triggers are as wide or as minor, and greedy
        // answers them sensibly.
        | DecisionKind::TriggerOrder => true,
        DecisionKind::ChooseObject => d.prompt.purpose != Purpose::PutOnBottom,
        DecisionKind::Priority
        | DecisionKind::Mode
        | DecisionKind::PlayOrDraw
        | DecisionKind::KeepOrMulligan
        | DecisionKind::Attacker
        | DecisionKind::AttackTarget
        | DecisionKind::Blocker
        | DecisionKind::BlockTarget
        | DecisionKind::DamageDivision => false,
    }
}

/// Each candidate's key: its player, the decision's kind and the option with the card it
/// names, if any, told apart as the searcher (`viewer`) tells it apart; then which of the
/// candidates with that much in common it is. A card the searcher knew at the root keys by
/// its slot, the same card in every world. One it knows only in this world (a card it drew)
/// keys by the card, and so does one the option itself shows: a spell cast face up from a
/// hidden hand ([CR 601.2a](https://yawgatog.com/resources/magic-rules/#R6012a): "To propose
/// the casting of a spell, a player first moves that card (or that copy of a card) from
/// where it is to the stack. It becomes the topmost object on the stack. It has all the
/// characteristics of the card"), a land played, a permanent turned face up. Any other card
/// it cannot see (a face-down permanent, a card picked from a library it cannot see) keys by
/// its slot, so the searcher never plans on a card it would not know.
pub(super) fn keys<L: Layout>(
    world: &State<L>,
    d: &Decision<L>,
    known: Bitboard<L::Slot>,
    viewer: Seat,
) -> Vec<u64> {
    let mut bases = Vec::with_capacity(d.len());
    for i in 0..d.len() {
        let c = Choice::at(i);
        let mut h = DefaultHasher::new();
        d.player.hash(&mut h);
        d.kind.hash(&mut h);
        let named = |slot: L::Slot, shows: bool| -> (Option<L::Slot>, usize) {
            if !known.contains(slot) && (shows || world.knows(viewer, slot)) {
                (None, world.definition(slot).key().index())
            } else {
                (Some(slot), 0)
            }
        };
        match d.candidates {
            Candidates::Objects(_) => {
                0u8.hash(&mut h);
                named(d.candidates.object(c).expect("an object"), false).hash(&mut h);
            }
            Candidates::Options(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => {
                let opt = d.candidates.option(c).expect("an option");
                1u8.hash(&mut h);
                match names_slot(opt) {
                    Some(slot) => {
                        named(slot, shows(opt)).hash(&mut h);
                        with_slot(opt, L::Slot::from_index(0)).hash(&mut h);
                    }
                    None => opt.hash(&mut h),
                }
            }
        }
        bases.push(h.finish());
    }
    bases
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            let ordinal = bases[..i].iter().filter(|&&o| o == b).count() as u64;
            b ^ ordinal.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        })
        .collect()
}

/// Whether taking an option shows everyone the card it names.
pub(super) fn shows<L: Layout>(opt: Opt<L>) -> bool {
    match opt {
        Opt::Cast { face, .. } => !face.is_face_down(),
        Opt::PlayLand(_) | Opt::PlayLandFace { .. } | Opt::TurnFaceUp(_) => true,
        _ => false,
    }
}

/// The slot an option names.
pub(crate) fn names_slot<L: Layout>(opt: Opt<L>) -> Option<L::Slot> {
    match opt {
        Opt::PlayLand(slot)
        | Opt::PlayLandFace { slot, .. }
        | Opt::Attack { slot, band: None }
        | Opt::AttackAll(slot)
        | Opt::Block(slot)
        | Opt::Lethal(slot)
        | Opt::Object(slot)
        | Opt::TurnFaceUp(slot)
        | Opt::PlotTop(slot)
        | Opt::Unlock { slot, .. }
        | Opt::Lock { slot, .. }
        | Opt::Cast { slot, .. }
        | Opt::Activate { slot, .. }
        | Opt::Mana { slot, .. }
        | Opt::Defender(Some(slot)) => Some(slot),
        _ => None,
    }
}

/// The option with the slot it names replaced.
pub(super) fn with_slot<L: Layout>(opt: Opt<L>, to: L::Slot) -> Opt<L> {
    match opt {
        Opt::PlayLand(_) => Opt::PlayLand(to),
        Opt::PlayLandFace { face, .. } => Opt::PlayLandFace { slot: to, face },
        Opt::Attack { band: None, .. } => Opt::attack(to),
        Opt::AttackAll(_) => Opt::AttackAll(to),
        Opt::Block(_) => Opt::Block(to),
        Opt::Lethal(_) => Opt::Lethal(to),
        Opt::Object(_) => Opt::Object(to),
        Opt::TurnFaceUp(_) => Opt::TurnFaceUp(to),
        Opt::PlotTop(_) => Opt::PlotTop(to),
        Opt::Unlock { door, .. } => Opt::Unlock { slot: to, door },
        Opt::Lock { door, .. } => Opt::Lock { slot: to, door },
        Opt::Cast { face, costs, .. } => Opt::Cast {
            slot: to,
            face,
            costs,
        },
        Opt::Activate { ability, .. } => Opt::Activate { slot: to, ability },
        Opt::Mana { color, .. } => Opt::Mana { slot: to, color },
        Opt::Defender(Some(_)) => Opt::Defender(Some(to)),
        other => other,
    }
}
