//! Blockers that can block a few attackers, but not every attacker they could, in the search for
//! the most blocking requirements a legal declaration of blockers can obey. "This creature can
//! block an additional creature each combat." makes one
//! ([`Governed::BlockAdditional`](vellum_card::Governed::BlockAdditional)), and so does one with a
//! counted number ([`Governed::BlockAdditionalAmount`](vellum_card::Governed::BlockAdditionalAmount)).
//!
//! What each of them blocks is chosen before the other blockers of [`BlockSearch`] are placed,
//! as a set of attackers no larger than its limit.
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use super::search::{BlockSearch, BlockerState};

/// A blocker with room for more than one attacker and fewer than it could block.
#[derive(Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "three independent blocking flags"
)]
pub(super) struct FewBlocks {
    /// The tracked attackers it can still block.
    pub(super) tracked: Vec<usize>,
    /// For each of `tracked`, how many requirements it obeys by blocking that attacker.
    pub(super) pairs: Vec<u32>,
    /// How many requirements it obeys by blocking anything.
    pub(super) required: u32,
    pub(super) can_block_plain: bool,
    /// The fewest blockers that a declaration with it has ([`super::company_to_block`]).
    pub(super) company: u16,
    pub(super) power: i64,
    pub(super) needs_greater: bool,
    /// Whether it is a declared blocker already, which adds nothing to how many creatures block.
    pub(super) declared: bool,
    /// How many more attackers it may block (see CR 509.1a).
    pub(super) left: usize,
}

/// The blockers of a declaration that can block a few attackers.
#[derive(Default)]
pub(super) struct Few {
    blockers: Vec<FewBlocks>,
    /// Upper bound on the requirements that blockers `idx..` obey.
    suffix_max: Vec<u32>,
    /// How many blocks blockers `idx..` can add.
    suffix_blocks: Vec<u32>,
}

/// The attackers' blockers so far, as the other steps of [`BlockSearch`] take them.
pub(super) struct Placed<'a> {
    pub(super) counts: &'a mut [u16],
    pub(super) any_restricted: &'a mut [u16],
    pub(super) any_chosen_restricted_only: &'a mut Vec<usize>,
}

impl Few {
    /// The blockers with a bound on what each can obey. `mb` is how many requirements each block
    /// of a tracked attacker obeys, whoever makes it.
    #[cold]
    #[inline(never)]
    pub(super) fn of(mut blockers: Vec<FewBlocks>, mb: impl Fn(usize) -> u32) -> Few {
        if blockers.is_empty() {
            return Few {
                blockers,
                suffix_max: Vec::new(),
                suffix_blocks: Vec::new(),
            };
        }
        // Blockers that nothing tells apart come together, so that the search can skip a choice
        // that only swaps two of them.
        let mut i = 0;
        while i < blockers.len() {
            let mut next = i + 1;
            for j in i + 1..blockers.len() {
                if blockers[j] == blockers[i] {
                    blockers.swap(next, j);
                    next += 1;
                }
            }
            i = next;
        }
        let mut suffix_max = vec![0u32; blockers.len() + 1];
        let mut suffix_blocks = vec![0u32; blockers.len() + 1];
        for (i, blocker) in blockers.iter().enumerate().rev() {
            let mut gains: Vec<u32> = (blocker.tracked.iter().zip(&blocker.pairs))
                .map(|(&attacker, pair)| mb(attacker) + pair)
                .collect();
            let blocks = blocker.left.min(blocker.tracked.len());
            suffix_blocks[i] = suffix_blocks[i + 1]
                + u32::try_from(blocks).expect("fewer attackers than fit in u32");
            vellum_kernel::sorting::by(&mut gains, |a, b| b.cmp(a));
            suffix_max[i] =
                suffix_max[i + 1] + blocker.required + gains.iter().take(blocker.left).sum::<u32>();
        }
        Few {
            blockers,
            suffix_max,
            suffix_blocks,
        }
    }
}

/// Whether the search tries the attackers of `one` before those of `other`: they are tried in
/// order, each blocked before it is left out.
fn tried_before(one: &[usize], other: &[usize]) -> bool {
    let ended = |attackers: &[usize]| {
        let end = std::iter::once(usize::MAX);
        attackers.iter().copied().chain(end).collect::<Vec<_>>()
    };
    ended(one) < ended(other)
}

impl BlockSearch {
    /// Branch over what each blocker of `few` from `idx` on blocks, then over the others.
    /// `previous` is what the blocker before it blocks.
    #[cold]
    #[inline(never)]
    pub(super) fn search_few(
        &mut self,
        few: &Few,
        idx: usize,
        previous: &[usize],
        state: BlockerState,
        placed: &mut Placed<'_>,
    ) {
        if self.hit_goal() {
            return;
        }
        if idx == few.blockers.len() {
            self.search_normal(
                0,
                0,
                0,
                state,
                placed.counts,
                placed.any_restricted,
                placed.any_chosen_restricted_only,
            );
            return;
        }
        if self.few_cant_improve(few, idx, placed) {
            return;
        }
        let mut chosen = Vec::new();
        self.choose_few(few, (idx, 0), previous, &mut chosen, state, placed);
    }

    /// Whether no choice for the blockers of `few` from `idx` on, and for the others after them, obeys
    /// more than the best found or reaches the goal.
    fn few_cant_improve(&self, few: &Few, idx: usize, placed: &Placed<'_>) -> bool {
        let blocks = few.suffix_blocks[idx] + self.normal_suffix_count[0];
        let bound = self.upper_bound(0, 0, blocks, placed.counts, placed.any_restricted)
            + few.suffix_max[idx];
        self.best.is_some_and(|best| bound <= best) || self.goal.is_some_and(|g| bound < g)
    }

    /// Goes on choosing what blocker `idx` blocks, from its attacker `option` on, with `chosen`
    /// chosen already.
    #[cold]
    #[inline(never)]
    fn choose_few(
        &mut self,
        few: &Few,
        (idx, option): (usize, usize),
        previous: &[usize],
        chosen: &mut Vec<usize>,
        state: BlockerState,
        placed: &mut Placed<'_>,
    ) {
        if self.hit_goal() || self.few_cant_improve(few, idx, placed) {
            return;
        }
        let blocker = &few.blockers[idx];
        // An undeclared creature that blocks is one creature more against the limit.
        let may_block = blocker.declared || state.total < self.limit;
        if may_block && chosen.len() < blocker.left && option < blocker.tracked.len() {
            let (attacker, pair) = (blocker.tracked[option], blocker.pairs[option]);
            if placed.counts[attacker] < self.attackers[attacker].maximum {
                placed.counts[attacker] += 1;
                self.pairs_chosen += pair;
                chosen.push(attacker);
                self.choose_few(few, (idx, option + 1), previous, chosen, state, placed);
                chosen.pop();
                self.pairs_chosen -= pair;
                placed.counts[attacker] -= 1;
            }
            self.choose_few(few, (idx, option + 1), previous, chosen, state, placed);
            return;
        }
        // Of two blockers that nothing tells apart, the first takes what is tried first.
        if idx > 0 && few.blockers[idx - 1] == *blocker && tried_before(chosen, previous) {
            return;
        }
        // Blocking an attacker that nothing tracks matters only as company for a creature that
        // can't block alone or needs greater power.
        let plain =
            may_block && blocker.can_block_plain && (self.most_company > 0 || self.has_any_greater);
        if !chosen.is_empty() || plain {
            let gained = if blocker.declared {
                0
            } else {
                blocker.required
            };
            self.pairs_chosen += gained;
            let after = if blocker.declared {
                state
            } else {
                state.add(1, blocker.company, blocker.power, blocker.needs_greater)
            };
            self.search_few(few, idx + 1, chosen, after, placed);
            self.pairs_chosen -= gained;
        }
        if chosen.is_empty() {
            self.search_few(few, idx + 1, chosen, state, placed);
        }
    }
}
