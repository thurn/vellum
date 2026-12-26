//! One tree of the search: its nodes, and growing it by iterations.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::Ordering;
use vellum_engine::rng::SplitMix64;
use vellum_engine::{
    Choice, Decision, GameTable, Layout, Observation, Outcome, PlayerSet, Profile, Replay, Scratch,
    Seat, State, Step, Stops, apply, next, observe,
};

use super::{EXPLORATION, ROLLOUTS, Sight};
use crate::eval::outcome_values;
use crate::rollout::{RolloutPolicy, rollout};
use crate::throws;
use crate::trees::{advance_fixed_world, chance_seeds, deal, visit};
use crate::wide::{Rerun, charge, ran_out};

/// Include the filter, which the engine omits from its saved decision hashes.
fn decision_hash<L: Layout>(d: &Decision<L>) -> u64 {
    let mut h = DefaultHasher::new();
    (d, d.filter).hash(&mut h);
    h.finish()
}

/// Where the rollout began. A decision that differed from the one stored at
/// the node needed a policy answer before the rollout could call `next`.
struct Leaf {
    answer: Option<Choice>,
    seed: u64,
}

/// The answers to the throws' questions an iteration came to ([`crate::throws`]), each with
/// how many choices of its path came before it. They have no node, so the path lacks them.
type Thrown = Vec<(usize, Choice)>;

/// One decision in a tree. Its children, one per candidate, are contiguous in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub(super) visits: u32,
    /// The sum of the rewards of the games through this node, for `mover`.
    pub(super) reward: f64,
    /// The player whose choice leads here.
    pub(super) mover: Seat,
    /// The first child's index, and how many there are; none until the node is expanded.
    pub(super) first: u32,
    pub(super) children: u16,
    decision: u64,
}

impl Node {
    pub(super) fn new(mover: Seat) -> Self {
        Self {
            visits: 0,
            reward: 0.0,
            mover,
            first: 0,
            children: 0,
            decision: 0,
        }
    }
}

/// One tree and what growing it needs.
#[derive(Debug)]
pub(super) struct Tree<L: Layout> {
    pub(super) nodes: Vec<Node>,
    /// The node of the decision being searched.
    pub(super) root: u32,
    /// The position at the root: the true state or a determinization of it.
    pub(super) state: State<L>,
    pub(super) rng: SplitMix64,
    chance: SplitMix64,
    pub(super) x: Scratch<L>,
}

impl<L: Layout> Tree<L> {
    /// A tree of one expanded root, for the position `obs` shows at decision `d`.
    pub(super) fn new(
        t: &GameTable,
        sight: Sight,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        seed: u64,
    ) -> Self {
        let mut rng = SplitMix64::new(seed);
        let state = deal(t, sight, obs, &mut rng);
        let mut tree = Tree {
            nodes: vec![Node::new(d.decider)],
            root: 0,
            state,
            rng,
            chance: chance_seeds(seed),
            x: Scratch::unchecked(),
        };
        tree.expand(0, d, decision_hash(d));
        tree
    }

    pub(super) fn visits(&self) -> u32 {
        self.nodes[self.root as usize].visits
    }

    /// The engine steps the tree's scratch has counted over its life.
    pub(super) fn steps(&self) -> u64 {
        self.x.counts.decisions + self.x.counts.silent
    }

    pub(super) fn children(&self) -> &[Node] {
        let root = self.nodes[self.root as usize];
        &self.nodes[root.first as usize..][..usize::from(root.children)]
    }

    pub(super) fn counts(&self) -> Vec<u32> {
        self.children().iter().map(|n| n.visits).collect()
    }

    /// Whether the root's child for `c` has children of its own, so it can root a search.
    pub(super) fn expanded(&self, c: Choice) -> bool {
        self.children()[usize::from(c.index())].children > 0
    }

    pub(super) fn grow(&mut self, t: &GameTable, policy: &RolloutPolicy, iterations: u32) {
        for _ in 0..iterations {
            // A stopped search ends as if its budget ran out (`crate::stop`).
            if crate::stop::ended() {
                return;
            }
            self.iterate(t, policy);
            ROLLOUTS.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Moves the root down to its child for `c`, if the game there reaches `d` with no other
    /// decision between and shows everything `obs` shows: had another player acted in the
    /// game, a tapped permanent, a counter or an entry on the stack would differ.
    pub(super) fn descend(
        &mut self,
        t: &GameTable,
        c: Choice,
        obs: Observation<'_, L>,
        d: &Decision<L>,
    ) -> bool {
        let child = self.nodes[self.root as usize].first + u32::from(c.index());
        if self.nodes[child as usize].decision != decision_hash(d) {
            return false;
        }
        let Some(s) = advance_fixed_world(&self.state, t, &mut self.x, c, obs, d) else {
            return false;
        };
        self.state = s;
        self.root = child;
        true
    }

    /// One iteration: from a copy of the root, select by UCB1 down to a child not yet played,
    /// play it out, and score the game for every node on the way. A game that runs out of
    /// `Small`'s room on the way is scored as it goes on in `Large` ([`crate::wide`]).
    fn iterate(&mut self, t: &GameTable, policy: &RolloutPolicy) {
        let chance = self.chance.next_u64();
        let mut s = visit(&self.state, chance);
        self.x.counts.copied();
        let mut path: [u32; 256] = [0; 256];
        let mut depth = 0;
        let mut node = self.root;
        let mut leaf = None;
        let mut thrown = Thrown::new();
        let outcome = 'game: loop {
            let child = self.select(node);
            path[depth] = child;
            depth += 1;
            let choice = Choice::at(child - self.nodes[node as usize].first);
            apply(&mut s, t, &mut self.x, &mut Replay, choice);
            if node == self.root {
                smart(&mut s);
            }
            let mut answer = None;
            if self.nodes[child as usize].visits > 0 && depth < path.len() {
                let below = loop {
                    let d = match next(&mut s, t, &mut self.x, &mut Replay) {
                        Step::Over(outcome) => break 'game outcome,
                        Step::Decide(d) => d,
                    };
                    // Where to throw a card is worked out, and the tree goes on to the next
                    // decision.
                    let x = &mut self.x;
                    let throw = throws::answer(policy, t, &d, || observe(&s, t, x, d.decider));
                    let Some(c) = throw else {
                        break d;
                    };
                    apply(&mut s, t, &mut self.x, &mut Replay, c);
                    thrown.push((depth, c));
                };
                let hash = decision_hash(&below);
                if self.nodes[child as usize].children == 0 {
                    self.expand(child, &below, hash);
                }
                if self.nodes[child as usize].decision == hash {
                    node = child;
                    continue;
                }
                // A different question has no child indices in this tree.
                let c = policy.choose(t, observe(&s, t, &mut self.x, below.decider), &below);
                policy.charge_shortcuts(&mut self.x);
                apply(&mut s, t, &mut self.x, &mut Replay, c);
                answer = Some(c);
            }
            let seed = self.rng.next_u64();
            leaf = Some(Leaf { answer, seed });
            s.reseed(seed);
            break rollout(&mut s, t, &mut self.x, policy);
        };
        let outcome = if ran_out(&s) {
            self.widened_outcome(t, policy, &path[..depth], &thrown, chance, leaf)
                .unwrap_or(outcome)
        } else {
            outcome
        };
        self.nodes[self.root as usize].visits += 1;
        // Max-n: each node adds the reward of the player who moves there.
        let values = outcome_values(outcome, s.players());
        for &n in &path[..depth] {
            let n = &mut self.nodes[n as usize];
            n.visits += 1;
            n.reward += values[n.mover.index()];
        }
    }

    /// The outcome of the iteration down `path` played again, if the root's state is `Small`:
    /// the same choices and throws, in `Small` and in `Large` from the engine call that ran out
    /// ([`Rerun`]), then the rollout in `Large` from the seed the leaf drew, if reached.
    #[cold]
    #[inline(never)]
    fn widened_outcome(
        &mut self,
        t: &GameTable,
        policy: &RolloutPolicy,
        path: &[u32],
        thrown: &[(usize, Choice)],
        chance: u64,
        leaf: Option<Leaf>,
    ) -> Option<Outcome> {
        let mut game = Rerun::new(visit(&self.state, chance), None)?;
        let mut node = self.root;
        let mut outcome = None;
        let mut thrown = thrown.iter().peekable();
        'path: for (depth, &child) in path.iter().enumerate() {
            // The tree's step to the decision at `node`, which reached it the first time and
            // so reaches it again.
            if depth > 0
                && let Some(over) = game.next(t)
            {
                outcome = Some(over);
                break;
            }
            let c = Choice::at(child - self.nodes[node as usize].first);
            game.apply(t, c);
            if depth == 0 {
                game.smart();
            }
            node = child;
            while let Some(&(_, c)) = thrown.next_if(|&&(after, _)| after == depth + 1) {
                outcome = game.next(t);
                if outcome.is_some() {
                    break 'path;
                }
                game.apply(t, c);
            }
        }
        if outcome.is_none()
            && let Some(c) = leaf.as_ref().and_then(|l| l.answer)
        {
            outcome = game.next(t);
            if outcome.is_none() {
                game.apply(t, c);
            }
        }
        let (mut s, mut x) = game.into_large(&mut self.x);
        let outcome = outcome.unwrap_or_else(|| {
            if let Some(leaf) = leaf {
                s.reseed(leaf.seed);
            } else {
                // The rollout repeats the last `next`. Keep both game streams
                // but consume the usual rollout seed so later selections agree.
                self.rng.next_u64();
            }
            rollout(&mut s, t, &mut x, policy)
        });
        charge(&mut self.x, &x);
        Some(outcome)
    }

    /// Gives `node` one child per candidate of its decision `d`.
    fn expand(&mut self, node: u32, d: &Decision<L>, hash: u64) {
        let first = self.nodes.len() as u32;
        self.nodes
            .extend((0..d.len()).map(|_| Node::new(d.decider)));
        let n = &mut self.nodes[node as usize];
        n.first = first;
        n.decision = hash;
        n.children = u16::try_from(d.len()).expect("decision fits in u16");
    }

    /// The child of `node` to play next: one not yet played, chosen at random, else the one
    /// with the highest UCB1 bound for the player choosing, the first of equals.
    fn select(&mut self, node: u32) -> u32 {
        let n = self.nodes[node as usize];
        let children = n.first..n.first + u32::from(n.children);
        let fresh = children
            .clone()
            .filter(|&c| self.nodes[c as usize].visits == 0)
            .count() as u64;
        if fresh > 0 {
            let pick = self.rng.below(fresh) as usize;
            return children
                .filter(|&c| self.nodes[c as usize].visits == 0)
                .nth(pick)
                .expect("a fresh child");
        }
        let log = crate::portable::ln(f64::from(n.visits));
        let mut best = (n.first, f64::NEG_INFINITY);
        for c in children {
            let child = &self.nodes[c as usize];
            let visits = f64::from(child.visits);
            let bound = child.reward / visits + EXPLORATION * (log / visits).sqrt();
            if bound > best.1 {
                best = (c, bound);
            }
        }
        best.0
    }
}

/// The profile below a tree's root. The root decision was offered under the game's profile;
/// below it the tree plays under the smart stops, with no player's passes asked, no mana
/// floated ahead of a payment, no activation offered that would do nothing, interchangeable
/// attackers declared in one pick and no priority between identical triggers once a player
/// has passed on the first, and no postcombat main phase after a quiet precombat one
/// ([`vellum_engine::Profile::passes_quiet_main`]), as the agent passes it in the game. The payment profile stays, so a payment in progress is never
/// asked under another. The budgets go back to search's, which a player game lifts
/// ([`State::search_limits`]).
pub(crate) fn smart<L: Layout>(s: &mut State<L>) {
    s.set_profile(Profile {
        stops: Stops::Smart,
        limits: s.search_limits(),
        breakpoint: None,
        full_control: PlayerSet::NOBODY,
        asks_targets: PlayerSet::NOBODY,
        taps_mana: PlayerSet::NOBODY,
        asks_payment: PlayerSet::NOBODY,
        asks_trigger_order: PlayerSet::NOBODY,
        hides_pointless: PlayerSet::EVERYONE,
        group_picks: PlayerSet::EVERYONE,
        passes_identical_triggers: PlayerSet::EVERYONE,
        passes_quiet_main: PlayerSet::EVERYONE,
        quiet_pointless: PlayerSet::NOBODY,
        ..s.profile()
    });
}
