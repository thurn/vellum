//! The branch-and-bound search for the most blocking requirements a legal declaration of
//! blockers can obey, when more than one attacker has a requirement or a minimum number of
//! blockers ([CR 509.1c]): "If the number of requirements that are being obeyed is fewer than
//! the maximum possible number of requirements that could be obeyed without disobeying any
//! restrictions, the declaration of blockers is illegal."
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use super::additional::{Few, FewBlocks, Placed};
use super::{
    Also, BlockBoard, BlockPair, Partners, TrackedAttacker, company_to_block,
    needs_greater_power_to_block,
};
use crate::card::Types;
use crate::continuous::rule_change;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

/// Running count and power summary of blockers chosen in [`BlockSearch`].
#[derive(Clone, Copy, Default)]
pub(super) struct BlockerState {
    pub(super) total: u16,
    /// The fewest blockers that a declaration with these has ([`company_to_block`]).
    pub(super) company: u16,
    pub(super) max_power: Option<i64>,
    pub(super) max_need: Option<i64>,
    /// The creatures that they need beside them, and which of those they are.
    partners: Partners,
}

/// What a blocker needs beside it, and what it is for the others.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Beside {
    /// The fewest blockers that a declaration with it has ([`company_to_block`]).
    company: u16,
    power: i64,
    needs_greater: bool,
    also: Also,
}

impl Beside {
    /// That of the creature in `slot`. The powers and kinds are read only if `counts`, in a game with a
    /// card that says something of blocking alone.
    fn of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, counts: bool) -> Beside {
        Beside {
            company: company_to_block(s, t, slot),
            power: if counts { s.power(t, slot).to_i64() } else { 0 },
            needs_greater: counts && needs_greater_power_to_block(s, t, slot),
            also: if counts {
                Also::of(s, t, slot, false)
            } else {
                Also::default()
            },
        }
    }
}

impl BlockerState {
    pub(super) fn add(self, count: u16, beside: Beside) -> Self {
        let Beside {
            company,
            power,
            needs_greater,
            also,
        } = beside;
        if count == 0 {
            return self;
        }
        Self {
            total: self.total + count,
            company: self.company.max(company),
            max_power: Some(self.max_power.map_or(power, |m| m.max(power))),
            max_need: if needs_greater {
                Some(self.max_need.map_or(power, |m| m.max(power)))
            } else {
                self.max_need
            },
            partners: self.partners.with(also, count.into()),
        }
    }
}

/// A class of interchangeable undeclared blockers that each block at most one attacker.
struct NormalClass {
    tracked: Vec<usize>,
    /// For each of `tracked`, how many requirements each blocker of the class obeys by
    /// blocking that attacker alone ([`RuleKind::BlocksIfAble`](crate::state::RuleKind)), with
    /// those it obeys by blocking anything
    /// ([`RuleKind::BlocksAnyIfAble`](crate::state::RuleKind)).
    pairs: Vec<u32>,
    can_block_plain: bool,
    beside: Beside,
    count: u16,
    max_mb: u32,
}

/// A class of interchangeable undeclared blockers that can block every tracked attacker they
/// could: any number of them, or as many as there are.
struct AnyClass {
    unrestricted: Vec<usize>,
    restricted: Vec<usize>,
    /// How many requirements to block one attacker each blocker of the class obeys by
    /// blocking every attacker of `unrestricted`.
    unrestricted_pairs: u32,
    /// Each requirement to block one attacker of `restricted`, obeyed when that attacker ends
    /// with its minimum.
    restricted_pairs: Vec<usize>,
    /// How many requirements to block each blocker of the class obeys by blocking anything.
    required: u32,
    can_block_plain: bool,
    beside: Beside,
    count: u16,
    unrestricted_mb: u32,
    restricted_mb: u32,
}

/// Branch-and-bound state for the blocker requirements search.
pub(super) struct BlockSearch {
    pub(super) attackers: Vec<TrackedAttacker>,
    normal: Vec<NormalClass>,
    any: Vec<AnyClass>,
    pub(super) limit: u16,
    /// The most company that any blocker needs, 0 if none needs any.
    pub(super) most_company: u16,
    pub(super) has_any_greater: bool,
    pub(super) goal: Option<u32>,
    pub(super) best: Option<u32>,
    /// How many creatures the normal classes `idx..` have.
    pub(super) normal_suffix_count: Vec<u32>,
    /// Upper bound on total `MustBlock` gain from normal classes `idx..`.
    normal_suffix_max: Vec<u32>,
    /// Upper bound on total `MustBlock` gain from any-number classes `idx..`.
    any_suffix_max: Vec<u32>,
    /// The requirements to block one attacker obeyed whatever else is declared, and those
    /// the blockers chosen so far obey.
    pairs_fixed: u32,
    pub(super) pairs_chosen: u32,
    /// For each requirement to block an attacker with a minimum number of blockers that a
    /// blocker blocking any number of attackers has, that attacker: obeyed only when it ends
    /// with its minimum.
    pairs_at_minimum: Vec<usize>,
}

/// Maximum requirements a legal completion can obey with the proposed block already
/// declared. When given a goal, stop as soon as a legal completion reaches it.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_lines)]
pub(super) fn best_block<L: Layout>(
    board: &BlockBoard<L>,
    s: &State<L>,
    t: &GameTable,
    extra_block: Option<BlockPair<L::Slot>>,
    goal: Option<u32>,
    required_pairs: &[BlockPair<L::Slot>],
) -> Option<u32> {
    let limit = board.limit;
    let defending = s.defending_players();
    let mut tracked_attackers: Vec<_> = board
        .tracked
        .iter()
        .map(|(slot, data)| {
            let mut data = data.clone();
            if let Some((blocker, attacker)) = extra_block
                && attacker == *slot
                && !s.object(blocker).blocks(attacker)
            {
                data.already += 1;
            }
            data
        })
        .collect();
    // More creatures already block an attacker than it allows (see CR 509.1b).
    if tracked_attackers.iter().any(|a| a.already > a.maximum) {
        return None;
    }

    let mut initial = BlockerState::default();
    let mut most_company = 0u16;
    let mut has_any_greater = false;
    let mut base_any_restricted = vec![0u16; tracked_attackers.len()];
    let mut normal: Vec<NormalClass> = Vec::new();
    let mut any: Vec<AnyClass> = Vec::new();
    let mut few: Vec<FewBlocks> = Vec::new();

    let multiple = rule_change::multiple_blocks_possible(t);
    // Every block that a creature could add obeys more, but for an attacker that wants exactly one
    // blocker. In a game with one, what each creature that can block several blocks is chosen.
    let chooses = board
        .tracked
        .iter()
        .any(|(_, attacker)| attacker.exactly_one != 0);
    // Whether it matters that a stack of like tokens is several creatures: one of them may have to
    // block beside another.
    let several =
        board.has_alone_rule || (board.tracked.iter()).any(|(_, attacker)| attacker.wanted() > 1);
    // The requirements of `slot` to block each tracked attacker.
    let pairs_of = |slot: L::Slot| -> Vec<u32> {
        let mut counts = vec![0u32; board.tracked.len()];
        for &(blocker, attacker) in required_pairs {
            if blocker == slot
                && let Some(i) = board.tracked.iter().position(|&(atk, _)| atk == attacker)
            {
                counts[i] += 1;
            }
        }
        counts
    };
    let mut pairs_fixed = 0u32;
    let mut pairs_at_minimum: Vec<usize> = Vec::new();
    // Each creature, with whether it is the proposed blocker and how many of its tokens are left. The
    // other tokens of a stack that the proposed blocker is one of come after it, as its company.
    let creatures = s.permanents_with_derived().flat_map(|(slot, derived)| {
        let is_extra = extra_block.is_some_and(|(blocker, _)| blocker == slot);
        let tokens = if L::Multiplicity::SUPPORTED && several {
            board.tokens_for_company(s, slot)
        } else {
            1
        };
        let rest = is_extra && tokens > 1 && !s.object(slot).is_blocking();
        let first = (slot, derived, is_extra, tokens);
        std::iter::once(first).chain(rest.then(|| (slot, derived, false, tokens - 1)))
    });
    for (slot, derived, is_extra_blocker, tokens) in vellum_card::OneAtATime(creatures) {
        let o = s.object(slot);
        // Another defending player's blockers are no company for a creature that can't block
        // alone and fill no limit of this player's (see CR 802.4b): `declared` holds only
        // the blockers that count.
        if o.is_blocking() && !board.declared.contains(slot) && !is_extra_blocker {
            continue;
        }
        let is_blocking = o.is_blocking() || is_extra_blocker;
        if is_blocking {
            pairs_fixed += board.any_required(slot);
            let beside = Beside::of(s, t, slot, board.has_alone_rule);
            initial = initial.add(1, beside);
            most_company = most_company.max(beside.company);
            has_any_greater |= beside.needs_greater;
            let pairs = if required_pairs.is_empty() {
                Vec::new()
            } else {
                pairs_of(slot)
            };
            // An already-blocking creature that can block several can still add blocks without
            // increasing `total_blockers`, as many as it has left past the proposed one.
            let mut left = if multiple
                && !crate::combat::tapped_bars_block(s, t, slot)
                && !rule_change::cant_block(s, t, slot)
            {
                rule_change::more_blocks(s, t, slot)
            } else {
                0
            };
            if left > 0
                && extra_block.is_some_and(|(blocker, atk)| blocker == slot && !o.blocks(atk))
            {
                left -= 1;
            }
            let adds = left > 0;
            if adds && (chooses || left < board.tracked.len()) {
                let open: Vec<usize> = (board.tracked.iter().enumerate())
                    .filter(|&(_, &(atk, _))| {
                        !o.blocks(atk)
                            && extra_block != Some((slot, atk))
                            && board.may_block(s, t, slot, atk)
                    })
                    .map(|(i, _)| i)
                    .collect();
                if left < open.len() || (chooses && !open.is_empty()) {
                    for (i, &(atk, _)) in board.tracked.iter().enumerate() {
                        if o.blocks(atk) || extra_block == Some((slot, atk)) {
                            pairs_fixed += pairs.get(i).copied().unwrap_or(0);
                        }
                    }
                    few.push(FewBlocks {
                        pairs: (open.iter())
                            .map(|&i| pairs.get(i).copied().unwrap_or(0))
                            .collect(),
                        tracked: open,
                        required: 0,
                        can_block_plain: false,
                        beside,
                        declared: true,
                        left,
                    });
                    continue;
                }
            }
            for (i, &(atk, _)) in board.tracked.iter().enumerate() {
                let already_blocks = o.blocks(atk) || extra_block == Some((slot, atk));
                let pair = pairs.get(i).copied().unwrap_or(0);
                if already_blocks {
                    pairs_fixed += pair;
                } else if adds && board.may_block(s, t, slot, atk) {
                    if tracked_attackers[i].counted() {
                        base_any_restricted[i] += 1;
                        pairs_at_minimum.extend(std::iter::repeat_n(i, pair as usize));
                    } else {
                        // Blocking a tracked attacker without a minimum or a maximum is
                        // always free and optimal.
                        tracked_attackers[i].already += 1;
                        pairs_fixed += pair;
                    }
                }
            }
            continue;
        }
        if !defending.contains(derived.controller)
            || !derived.types.contains(Types::CREATURE)
            || crate::combat::tapped_bars_block(s, t, slot)
            || board.unpaid.contains(slot)
            || rule_change::cant_block(s, t, slot)
        {
            continue;
        }
        let mut tracked: Vec<usize> = Vec::new();
        for (i, &(atk, _)) in board.tracked.iter().enumerate() {
            if board.may_block(s, t, slot, atk) {
                tracked.push(i);
            }
        }
        let can_block_plain = board.plain.any(|atk| board.may_block(s, t, slot, atk));
        if tracked.is_empty() && !can_block_plain {
            continue;
        }
        let beside = Beside::of(s, t, slot, board.has_alone_rule);
        most_company = most_company.max(beside.company);
        has_any_greater |= beside.needs_greater;
        let pairs = if required_pairs.is_empty() {
            vec![0; board.tracked.len()]
        } else {
            pairs_of(slot)
        };
        let required = board.any_required(slot);
        let left = if multiple {
            rule_change::more_blocks(s, t, slot)
        } else {
            0
        };
        if left > 0 && (chooses || left < tracked.len()) {
            let blocks = FewBlocks {
                pairs: tracked.iter().map(|&i| pairs[i]).collect(),
                tracked,
                required,
                can_block_plain,
                beside,
                declared: false,
                left,
            };
            few.extend(std::iter::repeat_n(blocks, usize::from(tokens)));
        } else if left > 0 {
            let mut unrestricted = Vec::new();
            let mut restricted = Vec::new();
            let mut unrestricted_pairs = 0u32;
            let mut restricted_pairs = Vec::new();
            for i in tracked {
                if tracked_attackers[i].counted() {
                    restricted.push(i);
                    restricted_pairs.extend(std::iter::repeat_n(i, pairs[i] as usize));
                } else {
                    unrestricted.push(i);
                    unrestricted_pairs += pairs[i];
                }
            }
            if let Some(existing) = any.iter_mut().find(|c| {
                c.unrestricted == unrestricted
                    && c.restricted == restricted
                    && c.unrestricted_pairs == unrestricted_pairs
                    && c.restricted_pairs == restricted_pairs
                    && c.required == required
                    && c.can_block_plain == can_block_plain
                    && c.beside == beside
            }) {
                existing.count += tokens;
            } else {
                let unrestricted_mb = unrestricted.iter().map(|&i| tracked_attackers[i].mb).sum();
                let restricted_mb = restricted.iter().map(|&i| tracked_attackers[i].mb).sum();
                any.push(AnyClass {
                    unrestricted,
                    restricted,
                    unrestricted_pairs,
                    restricted_pairs,
                    required,
                    can_block_plain,
                    beside,
                    count: tokens,
                    unrestricted_mb,
                    restricted_mb,
                });
            }
        } else {
            // Order tracked attackers by the most requirements a block obeys first, for
            // tighter pruning.
            let gain = |i: usize| tracked_attackers[i].mb + pairs[i] + required;
            let first_block =
                |i: usize| tracked_attackers[i].mbb + tracked_attackers[i].exactly_one;
            vellum_kernel::sorting::by(&mut tracked, |&a, &b| {
                gain(b)
                    .cmp(&gain(a))
                    .then_with(|| first_block(b).cmp(&first_block(a)))
                    .then_with(|| a.cmp(&b))
            });
            let class_pairs: Vec<u32> = tracked.iter().map(|&i| pairs[i] + required).collect();
            if let Some(existing) = normal.iter_mut().find(|c| {
                c.tracked == tracked
                    && c.pairs == class_pairs
                    && c.can_block_plain == can_block_plain
                    && c.beside == beside
            }) {
                existing.count += tokens;
            } else {
                let max_mb = tracked.iter().map(|&i| gain(i)).max().unwrap_or(0);
                normal.push(NormalClass {
                    tracked,
                    pairs: class_pairs,
                    can_block_plain,
                    beside,
                    count: tokens,
                    max_mb,
                });
            }
        }
    }

    if initial.total > limit {
        return None;
    }

    // Sort normal classes with highest `max_mb` first so good solutions are found early.
    normal.sort_unstable_by_key(|a| std::cmp::Reverse(a.max_mb));

    let mut normal_suffix_max = vec![0u32; normal.len() + 1];
    for i in (0..normal.len()).rev() {
        normal_suffix_max[i] =
            normal_suffix_max[i + 1] + u32::from(normal[i].count) * normal[i].max_mb;
    }
    let mut normal_suffix_count = vec![0u32; normal.len() + 1];
    for i in (0..normal.len()).rev() {
        normal_suffix_count[i] = normal_suffix_count[i + 1] + u32::from(normal[i].count);
    }
    let mut any_suffix_max = vec![0u32; any.len() + 1];
    for i in (0..any.len()).rev() {
        let restricted_pairs = u32::try_from(any[i].restricted_pairs.len())
            .expect("fewer requirements than fit in u32");
        any_suffix_max[i] = any_suffix_max[i + 1]
            + u32::from(any[i].count)
                * (any[i].unrestricted_mb
                    + any[i].restricted_mb
                    + any[i].unrestricted_pairs
                    + any[i].required
                    + restricted_pairs);
    }

    let few = Few::of(few, |attacker| tracked_attackers[attacker].mb);
    let mut counts: Vec<u16> = tracked_attackers.iter().map(|a| a.already).collect();
    let mut any_restricted = base_any_restricted;
    let mut any_chosen_restricted_only: Vec<usize> = Vec::new();
    let mut search = BlockSearch {
        attackers: tracked_attackers,
        normal,
        any,
        limit,
        most_company,
        has_any_greater,
        goal,
        best: None,
        normal_suffix_count,
        normal_suffix_max,
        any_suffix_max,
        pairs_fixed,
        pairs_chosen: 0,
        pairs_at_minimum,
    };

    search.search_few(
        &few,
        0,
        &[],
        initial,
        &mut Placed {
            counts: &mut counts,
            any_restricted: &mut any_restricted,
            any_chosen_restricted_only: &mut any_chosen_restricted_only,
        },
    );

    search.best
}

impl BlockSearch {
    /// Sound upper bound on the maximum requirements achievable from the current partial state,
    /// where the blockers still to be placed that block one attacker or a few can add at most
    /// `blocks` blocks. An attacker nothing blocks yet needs one of them to obey what its first
    /// blocker does, so of many copies of one attacker only as many count as there are blocks left.
    /// Likewise one that must be blocked by several creatures needs the blocks it is short of, so no
    /// attacker obeys more for each block left than the best of them can.
    #[cold]
    #[inline(never)]
    pub(super) fn upper_bound(
        &self,
        normal_idx: usize,
        any_idx: usize,
        blocks: u32,
        counts: &[u16],
        any_restricted: &[u16],
    ) -> u32 {
        let at_minimum =
            u32::try_from(self.pairs_at_minimum.len()).expect("fewer requirements than fit in u32");
        let mut ub = self.pairs_fixed + self.pairs_chosen + at_minimum;
        // A class that can block every attacker needs no more blockers for each of them.
        let every_attacker = any_idx < self.any.len();
        // The most that the attackers still short of blockers can obey, and the most of it for
        // each block: how many requirements some number of blocks obeys.
        let (mut short, mut best) = (0, (0, 1));
        for (i, a) in self.attackers.iter().enumerate() {
            ub += a.mb * u32::from(counts[i]);
            if a.counted() {
                ub += a.mb * u32::from(any_restricted[i]);
            }
            // Blockers are only ever added, so a second one breaks `exactly_one` for good.
            let first = a.mbb + if counts[i] <= 1 { a.exactly_one } else { 0 };
            let blocked = counts[i] + any_restricted[i];
            if every_attacker {
                ub += first + a.crowds.obeyed(u16::MAX);
                continue;
            }
            ub += a.crowds.obeyed(blocked);
            let mut gain = if blocked > 0 {
                ub += first;
                0
            } else {
                first
            };
            if gain * best.1 > best.0 {
                best = (gain, 1);
            }
            for (needed, times) in a.crowds.beyond(blocked) {
                gain += times;
                if gain * best.1 > best.0 * needed {
                    best = (gain, needed);
                }
            }
            short += gain;
        }
        ub += short.min(blocks.saturating_mul(best.0) / best.1);
        ub + self.normal_suffix_max[normal_idx] + self.any_suffix_max[any_idx]
    }

    /// Whether the search has already found a legal completion reaching the goal.
    #[cold]
    #[inline(never)]
    pub(super) fn hit_goal(&self) -> bool {
        self.goal.is_some_and(|g| self.best.is_some_and(|b| b >= g))
    }

    /// Branch over normal blocker classes, assigning counts of creatures from each class.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(super) fn search_normal(
        &mut self,
        class_idx: usize,
        opt_idx: usize,
        left_in_class: u16,
        state: BlockerState,
        counts: &mut [u16],
        any_restricted: &mut [u16],
        any_chosen_restricted_only: &mut Vec<usize>,
    ) {
        if self.hit_goal() {
            return;
        }
        if class_idx == self.normal.len() {
            self.search_any(0, state, counts, any_restricted, any_chosen_restricted_only);
            return;
        }
        let left = if opt_idx == 0 {
            self.normal[class_idx].count
        } else {
            left_in_class
        };
        let rem_limit = self.limit - state.total;
        let blocks = u32::from(left) + self.normal_suffix_count[class_idx + 1];
        let blocks = blocks.min(u32::from(rem_limit));
        let ub = self.upper_bound(class_idx + 1, 0, blocks, counts, any_restricted)
            + u32::from(left) * self.normal[class_idx].max_mb;
        if self.best.is_some_and(|b| ub <= b) || self.goal.is_some_and(|g| ub < g) {
            return;
        }

        let tracked_len = self.normal[class_idx].tracked.len();
        let has_plain = self.normal[class_idx].can_block_plain
            && (self.most_company > 0 || self.has_any_greater);
        let total_opts = tracked_len + usize::from(has_plain);

        if opt_idx == total_opts || left == 0 || rem_limit == 0 {
            self.search_normal(
                class_idx + 1,
                0,
                0,
                state,
                counts,
                any_restricted,
                any_chosen_restricted_only,
            );
            return;
        }

        let beside = self.normal[class_idx].beside;
        let greater_need = u16::from(
            self.has_any_greater
                && !beside.needs_greater
                && state.max_power.is_none_or(|m| beside.power > m),
        );
        let company_need = (self.most_company.saturating_sub(state.total))
            .max(greater_need)
            .max(beside.also.useful(state.partners));
        if opt_idx < tracked_len {
            let atk = self.normal[class_idx].tracked[opt_idx];
            let pair = self.normal[class_idx].pairs[opt_idx];
            let a = &self.attackers[atk];
            let room = a.maximum.saturating_sub(counts[atk]);
            let max_k = if a.mb > 0 || pair > 0 {
                left.min(rem_limit).min(room)
            } else {
                // Extra blockers matter only to reach this attacker's minimum or the number it
                // must be blocked by, or to give a blocker company, greater power or a creature it can't block without.
                let need = a.wanted().saturating_sub(counts[atk]);
                left.min(rem_limit).min(need.max(company_need)).min(room)
            };
            for k in (0..=max_k).rev() {
                counts[atk] += k;
                self.pairs_chosen += u32::from(k) * pair;
                let next_state = state.add(k, beside);
                self.search_normal(
                    class_idx,
                    opt_idx + 1,
                    left - k,
                    next_state,
                    counts,
                    any_restricted,
                    any_chosen_restricted_only,
                );
                counts[atk] -= k;
                self.pairs_chosen -= u32::from(k) * pair;
                if self.hit_goal() {
                    return;
                }
            }
        } else {
            // Plain attacker option: only useful as company or greater-power anchor.
            let max_k = left.min(rem_limit).min(company_need);
            for k in (0..=max_k).rev() {
                let next_state = state.add(k, beside);
                self.search_normal(
                    class_idx + 1,
                    0,
                    0,
                    next_state,
                    counts,
                    any_restricted,
                    any_chosen_restricted_only,
                );
                if self.hit_goal() {
                    return;
                }
            }
        }
    }

    /// Branch over the undeclared classes of [`AnyClass`], choosing how many of each class
    /// participate in blocking.
    #[cold]
    #[inline(never)]
    fn search_any(
        &mut self,
        any_idx: usize,
        state: BlockerState,
        counts: &mut [u16],
        any_restricted: &mut [u16],
        any_chosen_restricted_only: &mut Vec<usize>,
    ) {
        if self.hit_goal() {
            return;
        }
        if any_idx == self.any.len() {
            self.evaluate_leaf(state, counts, any_restricted, any_chosen_restricted_only);
            return;
        }
        let ub = self.upper_bound(self.normal.len(), any_idx, 0, counts, any_restricted);
        if self.best.is_some_and(|b| ub <= b) || self.goal.is_some_and(|g| ub < g) {
            return;
        }
        let rem_limit = self.limit - state.total;
        let max_k = self.any[any_idx].count.min(rem_limit);
        let beside = self.any[any_idx].beside;
        let restricted_only =
            self.any[any_idx].unrestricted.is_empty() && !self.any[any_idx].can_block_plain;

        for k in (0..=max_k).rev() {
            if k > 0 {
                for &atk in &self.any[any_idx].unrestricted {
                    counts[atk] += k;
                }
                for &atk in &self.any[any_idx].restricted {
                    any_restricted[atk] += k;
                }
                if restricted_only {
                    any_chosen_restricted_only.extend(std::iter::repeat_n(any_idx, usize::from(k)));
                }
                self.pairs_chosen += u32::from(k)
                    * (self.any[any_idx].unrestricted_pairs + self.any[any_idx].required);
                for _ in 0..k {
                    let pairs = &self.any[any_idx].restricted_pairs;
                    self.pairs_at_minimum.extend_from_slice(pairs);
                }
            }
            let next_state = state.add(k, beside);
            self.search_any(
                any_idx + 1,
                next_state,
                counts,
                any_restricted,
                any_chosen_restricted_only,
            );
            if k > 0 {
                if restricted_only {
                    let len = any_chosen_restricted_only.len();
                    any_chosen_restricted_only.truncate(len - usize::from(k));
                }
                for &atk in &self.any[any_idx].unrestricted {
                    counts[atk] -= k;
                }
                for &atk in &self.any[any_idx].restricted {
                    any_restricted[atk] -= k;
                }
                self.pairs_chosen -= u32::from(k)
                    * (self.any[any_idx].unrestricted_pairs + self.any[any_idx].required);
                let added = usize::from(k) * self.any[any_idx].restricted_pairs.len();
                let len = self.pairs_at_minimum.len();
                self.pairs_at_minimum.truncate(len - added);
            }
            if self.hit_goal() {
                return;
            }
        }
    }

    /// Whether each of `chosen`, blockers of any number of attackers given by their class that can
    /// block only attackers with a minimum or a maximum, blocks at least one of them: an attacker
    /// whose minimum is reached, and that not too many others block.
    #[cold]
    #[inline(never)]
    fn each_blocks(&self, counts: &[u16], any_restricted: &[u16], chosen: &[usize]) -> bool {
        let room: Vec<usize> = (self.attackers.iter().enumerate())
            .map(|(i, a)| match a.kept(counts[i] + any_restricted[i]) {
                Some(_) => usize::from(a.maximum.saturating_sub(counts[i])),
                None => 0,
            })
            .collect();
        let mut blocks = vec![None; chosen.len()];
        (0..chosen.len()).all(|blocker| {
            let mut tried = vec![false; room.len()];
            self.find_block(blocker, chosen, &room, &mut blocks, &mut tried)
        })
    }

    /// Finds `blocker` an attacker with room left, moving the blockers already given one to
    /// others where that makes room.
    fn find_block(
        &self,
        blocker: usize,
        chosen: &[usize],
        room: &[usize],
        blocks: &mut [Option<usize>],
        tried: &mut [bool],
    ) -> bool {
        for &attacker in &self.any[chosen[blocker]].restricted {
            if room[attacker] == 0 || std::mem::replace(&mut tried[attacker], true) {
                continue;
            }
            let there: Vec<usize> = (0..blocks.len())
                .filter(|&other| blocks[other] == Some(attacker))
                .collect();
            if there.len() < room[attacker]
                || (there.into_iter())
                    .any(|other| self.find_block(other, chosen, room, blocks, tried))
            {
                blocks[blocker] = Some(attacker);
                return true;
            }
        }
        false
    }

    /// Evaluates a complete assignment at a leaf, resolving attackers' minimums for `any_number`
    /// blockers and checking the company each blocker needs and the blocking minimums.
    #[cold]
    #[inline(never)]
    fn evaluate_leaf(
        &mut self,
        state: BlockerState,
        counts: &[u16],
        any_restricted: &[u16],
        any_chosen_restricted_only: &[usize],
    ) {
        if state.total < state.company
            || state.partners.unmet()
            || state
                .max_need
                .is_some_and(|n| state.max_power.is_none_or(|m| m <= n))
        {
            return;
        }
        if !any_chosen_restricted_only.is_empty()
            && !self.each_blocks(counts, any_restricted, any_chosen_restricted_only)
        {
            return;
        }
        let mut obeyed = self.pairs_fixed + self.pairs_chosen;
        for &i in &self.pairs_at_minimum {
            let kept = self.attackers[i].kept(counts[i] + any_restricted[i]);
            if kept.is_some_and(|kept| kept > 0) {
                obeyed += 1;
            }
        }
        for (i, a) in self.attackers.iter().enumerate() {
            if counts[i] > a.maximum {
                return;
            }
            let final_count = match a.kept(counts[i] + any_restricted[i]) {
                Some(kept) => kept,
                None if counts[i] == 0 => 0,
                // A declared block can't be taken back to leave the attacker unblocked.
                None => return,
            };
            obeyed += a.obeyed(final_count);
        }
        self.best = Some(self.best.map_or(obeyed, |cur| cur.max(obeyed)));
    }
}
