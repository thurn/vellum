//! How a decision's trees grow in rounds, when the rounds may stop early, and which root
//! candidate they choose: the most visited, by means, or the anchored default answer.

use super::paired::PAIRED_ERRORS;
use super::tree::Tree;
use super::{ANCHOR_ERRORS, ANCHOR_MARGIN, MEANS_ERRORS, MEANS_FLOOR, ROUNDS};
use crate::rollout::RolloutPolicy;
use vellum_engine::{Choice, GameTable, Layout};

/// When a run of rounds may end before its last.
#[derive(Clone, Copy, Debug)]
pub(super) enum Stop {
    /// Every round runs.
    Never,
    /// Once the leader is settled over the whole budget.
    Settled,
    /// As [`Stop::Settled`], or once the root candidate with this index, the default answer,
    /// leads and is settled over the free rounds ([`Options::cede`]).
    Ceded(usize),
}

/// How a decision's work is shared among its trees: each tree's share, the credit its kept
/// visits bring, its work and iterations when the decision began, and the threads.
pub(super) struct Plan<'a> {
    pub(super) shares: &'a [u64],
    pub(super) credit: &'a [u64],
    pub(super) start: &'a [(u64, u64)],
    pub(super) threads: usize,
}

/// An anchored search's check of its choice against the default answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorCheck {
    /// The default answer, from the combat planner, live expert or greedy policy.
    pub greedy: Choice,
    /// The search's own choice: the candidate visited most.
    pub search: Choice,
    /// The mean reward difference between the search choice and the default, and its standard error.
    pub lead: f64,
    pub error: f64,
    /// Number of trees that visited both choices, or worlds in a turn search.
    pub trees: u16,
    /// Number of completed pairs for a paired check, including zero when the budget ran out.
    pub pairs: Option<u64>,
}

impl AnchorCheck {
    /// Whether the search's choice leads the default answer clearly enough to be played instead:
    /// by [`ANCHOR_MARGIN`] and the standard error threshold for the comparison.
    /// Paired rollouts need two completed pairs to estimate an error.
    #[must_use]
    pub fn overrides(&self) -> bool {
        if let Some(pairs) = self.pairs {
            return self.search != self.greedy
                && pairs >= 2
                && self.lead >= ANCHOR_MARGIN.max(PAIRED_ERRORS * self.error);
        }
        let noise = if self.trees > 1 {
            ANCHOR_ERRORS * self.error
        } else {
            0.0
        };
        self.search != self.greedy && self.trees > 0 && self.lead > ANCHOR_MARGIN.max(noise)
    }

    /// The candidate an anchored search plays.
    #[must_use]
    pub fn played(&self) -> Choice {
        if self.overrides() {
            self.search
        } else {
            self.greedy
        }
    }
}

/// The check of choice `search` against the default answer across `trees`.
pub(super) fn check<L: Layout>(trees: &[Tree<L>], search: Choice, default: Choice) -> AnchorCheck {
    let leads: Vec<f64> = trees
        .iter()
        .filter_map(|tree| {
            let mean = |c: Choice| {
                let n = tree.child(tree.root, tree.root_keys[usize::from(c.index())])?;
                let n = &tree.nodes[n as usize];
                (n.visits > 0).then(|| n.reward / f64::from(n.visits))
            };
            Some(mean(search)? - mean(default)?)
        })
        .collect();
    let (lead, error) = mean_and_error(&leads);
    AnchorCheck {
        greedy: default,
        search,
        lead,
        error,
        trees: u16::try_from(leads.len()).unwrap_or(u16::MAX),
        pairs: None,
    }
}

/// The mean of `xs` and its standard error: 0 for both when empty, the error 0 for one.
pub(super) fn mean_and_error(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    if xs.is_empty() {
        return (0.0, 0.0);
    }
    let mean = xs.iter().sum::<f64>() / n;
    if xs.len() < 2 {
        return (mean, 0.0);
    }
    let variance = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, (variance / n).sqrt())
}

/// Grows each tree to its target on `threads` threads, each taking the next tree not yet
/// grown, fewer while the app animates ([`crate::pace`]): a tree's growth depends on nothing
/// but itself, so neither does the move.
pub(super) fn grow_parallel<L: Layout>(
    t: &GameTable,
    policy: &RolloutPolicy,
    trees: &mut [Tree<L>],
    targets: &[u64],
    threads: usize,
) {
    crate::pace::share(trees, threads, |tree, i, held| {
        tree.grow_until(t, policy, targets[i], held)
    });
}

/// The candidate visited most, if it is settled: no other could overtake it by the end of
/// round `horizon` of `plan` if every iteration the work left until then buys, at what this
/// decision's iterations have cost each tree, went its way. Equals are told apart by their
/// mean, so every other must stay strictly behind.
pub(super) fn settled<L: Layout>(
    trees: &[Tree<L>],
    plan: &Plan<'_>,
    horizon: u64,
) -> Option<usize> {
    let mut left = 0u64;
    for ((tree, &share), (&credit, &(w0, i0))) in trees
        .iter()
        .zip(plan.shares)
        .zip(plan.credit.iter().zip(plan.start))
    {
        let spent = tree.work.saturating_sub(w0);
        let iterations = tree.iterations - i0;
        let remaining = (share * horizon / ROUNDS)
            .saturating_sub(credit)
            .saturating_sub(spent);
        let cost = if iterations > 0 {
            spent.div_ceil(iterations).max(1)
        } else {
            1
        };
        left += remaining.div_ceil(cost);
    }
    let (visits, rewards) = totals(trees);
    let best = leader(&visits, &rewards);
    visits
        .iter()
        .enumerate()
        .all(|(i, &n)| i == best || u64::from(visits[best]) > u64::from(n) + left)
        .then_some(best)
}

/// The candidate visited most; of equals, the one with the best mean reward, then the first.
/// Not the first alone: that is passing, in a priority decision, and visits tie most often
/// where the search cannot tell its candidates apart.
pub(super) fn leader(visits: &[u32], rewards: &[f64]) -> usize {
    let mean = |i: usize| {
        if visits[i] == 0 {
            f64::NEG_INFINITY
        } else {
            rewards[i] / f64::from(visits[i])
        }
    };
    let mut best = 0;
    for (i, &n) in visits.iter().enumerate() {
        if n > visits[best] || (n == visits[best] && mean(i) > mean(best)) {
            best = i;
        }
    }
    best
}

/// With [`Options::means`], the root candidate to play given each tree's root visits and
/// rewards per candidate (`stats[tree][candidate]`): the one with the best tree-averaged mean
/// among those with at least a [`MEANS_FLOOR`]th of the most visited candidate's visits,
/// unless the most visited candidate's mean is within the noise across trees of it, in which
/// case the most visited. The noise is [`MEANS_ERRORS`] standard errors of the lead, tree by
/// tree, over the trees that visited both, and at least two must have: one tree's lead has no
/// measured noise. Where the vote and the means agree, it is [`leader`]'s choice.
pub(super) fn by_means(stats: &[Vec<Option<(u32, f64)>>]) -> usize {
    let n = stats.first().map_or(0, Vec::len);
    let mut visits = vec![0u32; n];
    let mut rewards = vec![0.0; n];
    for tree in stats {
        for (i, &(v, r)) in tree
            .iter()
            .enumerate()
            .filter_map(|(i, c)| Some((i, c.as_ref()?)))
        {
            visits[i] += v;
            rewards[i] += r;
        }
    }
    let voted = leader(&visits, &rewards);
    let means = crate::mcts::tree_means(n, stats.iter().map(|t| t.iter().copied()));
    let floor = visits.get(voted).map_or(0, |&v| v.div_ceil(MEANS_FLOOR));
    let mut best = voted;
    for i in 0..n {
        if visits[i] >= floor.max(1)
            && let (Some(m), Some(b)) = (means[i], means[best])
            && m > b
        {
            best = i;
        }
    }
    if best == voted {
        return voted;
    }
    let mean = |c: &Option<(u32, f64)>| c.filter(|&(v, _)| v > 0).map(|(v, r)| r / f64::from(v));
    let leads: Vec<f64> = stats
        .iter()
        .filter_map(|tree| Some(mean(&tree[best])? - mean(&tree[voted])?))
        .collect();
    let (lead, error) = mean_and_error(&leads);
    if leads.len() >= 2 && lead > MEANS_ERRORS * error && lead > 0.0 {
        best
    } else {
        voted
    }
}

/// Each tree's root visits and rewards per candidate of the root decision, `None` for a
/// candidate it never expanded.
pub(super) fn root_stats<L: Layout>(trees: &[Tree<L>]) -> Vec<Vec<Option<(u32, f64)>>> {
    trees
        .iter()
        .map(|tree| {
            tree.root_children()
                .into_iter()
                .map(|node| {
                    node.map(|n| (tree.nodes[n as usize].visits, tree.nodes[n as usize].reward))
                })
                .collect()
        })
        .collect()
}

/// The root visits and rewards per candidate of the root decision, summed across `trees` in
/// order.
pub(super) fn totals<L: Layout>(trees: &[Tree<L>]) -> (Vec<u32>, Vec<f64>) {
    let n = trees.first().map_or(0, |t| t.decision.len());
    let mut visits = vec![0; n];
    let mut rewards = vec![0.0; n];
    for tree in trees {
        for (i, node) in tree.root_children().into_iter().enumerate() {
            if let Some(node) = node {
                visits[i] += tree.nodes[node as usize].visits;
                rewards[i] += tree.nodes[node as usize].reward;
            }
        }
    }
    (visits, rewards)
}
