//! The choice of plain sources and of extra sources without a price for a rich payment.
//!
//! Implements: none. Enumerates which sources a sequence plan of `mana::rich` taps.

use vellum_card::mana::HybridCounts as _;
use vellum_kernel::{Number as _, UnsignedNumber};

use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::Layout;

use super::super::pool::pay_unit;
use super::super::solver::RememberedSet;
use super::super::sources::Sources;
use super::super::{KINDS, Taps};
use super::payability::exact_concrete_spend;
use super::waste::Wastes;
use super::{RichSupply, Step};

/// Extra sources whose mana abilities all lack a price, such as lands under Mana Flare, that
/// make the same mana: each kind of mana one member can make, and for each member, the
/// activation that makes each. Such sources are never branched on in the search for plans:
/// a [`Walk`] chooses how many members a payment taps and for what, as it does for a plain
/// class, because what one makes does not depend on when it is activated. Members are always
/// tapped in order, so that two payments that differ only in which of two such sources they
/// tap are one.
/// `(unrestricted_made, restricted_made, rider)` for one outcome of a [`Free`] source.
type FreeOutcome<M> = ([M; KINDS], [M; KINDS], bool);

pub(super) struct Free<M> {
    /// The extra's index in [`Sources::extras`] and the activation for each of `outcomes`.
    members: Vec<(u16, Vec<usize>)>,
    outcomes: Vec<FreeOutcome<M>>,
    /// The most mana one activation makes.
    most: u64,
    consumed: bool,
}

impl<M: UnsignedNumber> Free<M> {
    /// The free sources of `sources`, for a payment that has a use for `need` mana at most.
    pub(super) fn of<L: Layout<Mana = M>>(
        sources: &Sources<L>,
        need: u64,
    ) -> Result<Vec<Self>, Full> {
        let mut free: Vec<Self> = Vec::new();
        let mut made_by: Vec<(FreeOutcome<M>, usize)> = Vec::new();
        for (ei, extra) in sources.extras.iter().enumerate() {
            if !is_free(sources, ei) {
                continue;
            }
            made_by.clear();
            extra.each_outcome(|outcome| {
                let act = &extra.activations[outcome.activation];
                if super::prune::beyond_need(act, need) {
                    return;
                }
                let key = (outcome.unrestricted, outcome.restricted, act.rider);
                if !made_by.iter().any(|&(m, _)| m == key) {
                    made_by.push((key, outcome.activation));
                }
            })?;
            vellum_kernel::sorting::sort(&mut made_by);
            let consumed = extra.activations.iter().any(|a| a.consumed);
            let acts: Vec<usize> = made_by.iter().map(|&(_, a)| a).collect();
            let member = (u16::try_from(ei).expect("fits u16"), acts);
            let outcomes = made_by.iter().map(|&(made, _)| made);
            if let Some(group) = free
                .iter_mut()
                .find(|g| g.consumed == consumed && g.outcomes.iter().copied().eq(outcomes.clone()))
            {
                group.members.push(member);
                continue;
            }
            if extra.most > 0 {
                free.push(Free {
                    members: vec![member],
                    outcomes: outcomes.collect(),
                    most: extra.most,
                    consumed,
                });
            }
        }
        Ok(free)
    }
}

/// Whether a payment may activate all of extra `ei` of `sources` up front ([`super::Extra::is_free`]).
pub(super) fn is_free<L: Layout>(sources: &Sources<L>, ei: usize) -> bool {
    sources.extras[ei].is_free()
}

/// What a [`Walk`] has chosen: remembered mana, plain sources, and the members of [`Free`]
/// sources, as the steps that activate them.
pub(super) struct Chosen<L: Layout> {
    pub(super) rem_used: RememberedSet,
    pub(super) taps: Taps<L>,
    /// `(class_index, color_index)` for each plain source this payment taps.
    pub(super) plain: Vec<(u8, u8)>,
    pub(super) extra_used: Taps<L>,
    /// The activations of [`Free`] sources this payment makes.
    pub(super) steps: Vec<Step<L::Mana>>,
}

/// The spell or ability's cost and the prices of the mana abilities chosen to pay it.
/// The walk requires every unit of the total and uses the representable symbols to reject
/// choices that cannot pay. The caller still checks each price in activation order.
pub(super) struct WalkCost {
    exact_total: u64,
    minimum_symbols: ManaCost<u32, u64>,
    /// What the priced activations make in all, and the least of their prices.
    priced: Option<(u64, u64)>,
    /// Chosen unspent-mana doubling activations: `(doubles_mask, multiplier, price_total)`.
    doublers: Vec<(u8, u64, u64)>,
    /// Cost plus non-doubler prices (before doubling).
    base_cost: u64,
    /// Colored and colorless symbols of the spell or ability cost alone.
    cost_symbols: [u64; KINDS],
}

impl WalkCost {
    pub(super) fn new(cost: ManaCost<u64, u64>) -> Self {
        Self {
            exact_total: cost.total(0),
            minimum_symbols: cost.map_generic(|_| 0),
            priced: None,
            doublers: Vec::new(),
            base_cost: cost.total(0),
            cost_symbols: cost.symbols,
        }
    }

    /// Adds the price of an activation that makes `made` mana.
    pub(super) fn add_price(&mut self, price: ManaCost, made: u64) {
        let total = price.total(0);
        self.exact_total = self.exact_total.saturating_add(total);
        self.base_cost = self.base_cost.saturating_add(total);
        add_symbols(&mut self.minimum_symbols, price);
        let (all, least) = self.priced.unwrap_or((0, total));
        self.priced = Some((all.saturating_add(made), least.min(total)));
    }

    /// Adds a doubling activation whose mana depends on the unspent pool left after its price.
    pub(super) fn add_doubler(&mut self, price: ManaCost, made: u64, mask: u8, multiplier: u64) {
        let total = price.total(0);
        self.exact_total = self.exact_total.saturating_add(total);
        self.doublers.push((mask, multiplier, total));
        let (all, least) = self.priced.unwrap_or((0, total));
        self.priced = Some((all.saturating_add(made), least.min(total)));
    }

    /// The least mana the pool, the chosen sources and the priced activations make together in
    /// a payment. It covers the cost and the prices, and the activation made first is paid for
    /// without the mana of any priced activation: beside "{5}, {T}: Add five mana in any
    /// combination of colors.", other sources make at least five.
    fn least_made(&self) -> u64 {
        let first = (self.priced).map_or(0, |(made, least)| made.saturating_add(least));
        if self.doublers.is_empty() {
            return self.exact_total.max(first);
        }
        let mut need = self.base_cost;
        for &(_, mult, price) in self.doublers.iter().rev() {
            let factor = 1u64.saturating_add(mult).max(1);
            need = need.div_ceil(factor).saturating_add(price);
        }
        need.max(first)
    }
}

/// Adds the colored, colorless and hybrid symbols of `price` to those of `cost`.
pub(super) fn add_symbols<N>(cost: &mut ManaCost<N, u64>, price: ManaCost) {
    for (symbol, more) in cost.symbols.iter_mut().zip(price.symbols) {
        *symbol = symbol.saturating_add(u64::from(more));
    }
    for (pair, count) in price.hybrid.pairs() {
        let index = vellum_card::Hybrid::pair(pair).expect("a hybrid pair");
        let sum = (cost.hybrid.count(index)).saturating_add(u64::from(count));
        cost.hybrid = (cost.hybrid.try_with_count(index, sum)).expect("wide symbols fit");
    }
}

/// The ways to choose, beside all of `pool`, the remembered mana, the untapped members of each
/// class and the unused members of each [`Free`] source, and the color or outcome of each, that
/// together make at least the exact total and pay the represented symbols. The caller checks
/// the exact payment and tells the walk whether to keep adding sources.
pub(super) struct Walk<'a, L: Layout> {
    cost: WalkCost,
    /// [`WalkCost::least_made`].
    least_made: u64,
    pool: [L::Mana; KINDS],
    sources: &'a Sources<L>,
    free: &'a [Free<L::Mana>],
    /// Whether it may tap a class of the larger amount of a source whose mana abilities make
    /// two amounts (`Class::is_alternative`): without, it taps such a source for its smaller.
    tap_alternatives: bool,
    /// The sets of sources it adds nothing to, since only wasteful payments tap them.
    wastes: Option<&'a Wastes<'a, L>>,
}

/// What a walk does with the sources it chose and the unrestricted pool they leave. `None` says
/// that no order of activations pays, so the walk adds sources; `Some(false)` ends the walk.
type OnChoice<'a, L> = &'a mut dyn FnMut(&Chosen<L>, [<L as Layout>::Mana; KINDS]) -> Option<bool>;

impl<'a, L: Layout> Walk<'a, L> {
    pub(super) fn new(
        cost: WalkCost,
        pool: [L::Mana; KINDS],
        sources: &'a Sources<L>,
        free: &'a [Free<L::Mana>],
        tap_alternatives: bool,
        wastes: Option<&'a Wastes<'a, L>>,
    ) -> Self {
        Walk {
            least_made: cost.least_made(),
            cost,
            pool,
            sources,
            free,
            tap_alternatives,
            wastes,
        }
    }

    /// Calls `f` with each choice whose mana pays the cost and the unrestricted pool the
    /// choice produced. Where `f` returns `None`, no order of activations pays, so the walk
    /// goes on adding sources. `Some(false)` ends the walk.
    pub(super) fn each(&self, extra_used: Taps<L>, f: OnChoice<'_, L>) {
        let mut ch = Chosen {
            rem_used: 0,
            taps: crate::layout::Table::filled(0),
            plain: Vec::new(),
            extra_used,
            steps: Vec::new(),
        };
        let pool_sum: u64 = self
            .pool
            .iter()
            .fold(0u64, |a, &n| a.saturating_add(n.to_u64()));
        let mut most = pool_sum + u64::try_from(self.sources.remembered().len()).expect("fits");
        for (i, c) in self.sources.classes().iter().enumerate() {
            most += u64::from(avail_class(self.sources, &ch.taps, i)) * u64::from(c.amount);
        }
        for fr in self.free {
            most += self.free_avail(fr, &ch) * fr.most;
        }
        if most < self.least_made {
            return;
        }
        self.walk(0, 0, pool_sum, most - pool_sum, true, &mut ch, f);
    }

    fn free_avail(&self, fr: &Free<L::Mana>, ch: &Chosen<L>) -> u64 {
        fr.members
            .iter()
            .map(|&(e, _)| {
                let e = usize::from(e);
                // Unused members; saturating at 0 means none left.
                u64::from(
                    self.sources.extras[e]
                        .count
                        .saturating_sub(ch.extra_used[e]),
                )
            })
            .sum()
    }

    /// Chooses position `pos` onward: the remembered mana, then the classes, then the free
    /// sources. `must` counts the sources chosen, each of which pays at least one unit of the
    /// cost or a price in a payment that needs it. This bounds the number of chosen sources by
    /// the full mana total. `have_max` is the most mana the pool and the chosen sources make.
    /// `remaining` bounds what the pool could gain from the positions still to visit.
    /// `fresh` says the last position chose a source, so `ch` has not been offered to `f`.
    #[allow(clippy::too_many_arguments)]
    fn walk(
        &self,
        pos: usize,
        must: u64,
        have_max: u64,
        remaining: u64,
        fresh: bool,
        ch: &mut Chosen<L>,
        f: OnChoice<'_, L>,
    ) -> bool {
        if have_max + remaining < self.least_made {
            return true;
        }
        let rem_len = self.sources.remembered().len();
        let classes = self.sources.classes();
        let end = rem_len + classes.len() + self.free.len();
        if fresh
            && have_max >= self.least_made
            && let Some(pool) = self.paying_pool(ch)
        {
            // One more source would be one the payment does not need, unless no order of
            // activations pays with these.
            match f(ch, pool) {
                Some(more) => return more,
                None if pos == end => return true,
                None => {}
            }
        }
        if pos == end || must == self.cost.exact_total {
            return true;
        }
        if pos < rem_len {
            let bit: RememberedSet = 1 << pos;
            let remaining = remaining - 1;
            let mut more = true;
            if self.sources.spends_in_order(ch.rem_used, pos) {
                ch.rem_used |= bit;
                more = self.walk(pos + 1, must + 1, have_max + 1, remaining, true, ch, f);
                ch.rem_used &= !bit;
            }
            return more && self.walk(pos + 1, must, have_max, remaining, false, ch, f);
        }
        if pos < rem_len + classes.len() {
            return self.walk_class(pos, pos - rem_len, must, have_max, remaining, ch, f);
        }
        let fr = &self.free[pos - rem_len - classes.len()];
        let avail = self.free_avail(fr, ch);
        let remaining = remaining - avail * fr.most;
        // Every free group makes some mana. Skip the tap counts the next walk would
        // reject before checking payment, even if every later source made its maximum.
        let min_taps = self
            .least_made
            .saturating_sub(have_max + remaining)
            .div_ceil(fr.most);
        let max_taps = avail.min(self.cost.exact_total - must);
        for n in min_taps..=max_taps {
            let more = choose_outcomes(self.sources, fr, 0, n, ch, &mut |ch| {
                self.walk(
                    pos + 1,
                    must + n,
                    have_max + n * fr.most,
                    remaining,
                    n > 0,
                    ch,
                    f,
                )
            });
            if !more {
                return false;
            }
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn walk_class(
        &self,
        pos: usize,
        ci: usize,
        must: u64,
        have_max: u64,
        remaining: u64,
        ch: &mut Chosen<L>,
        f: OnChoice<'_, L>,
    ) -> bool {
        let c = &self.sources.classes()[ci];
        let avail = if self.sources.waits_for_part(ci, &ch.taps) {
            0
        } else {
            avail_class(self.sources, &ch.taps, ci)
        };
        let amount = u64::from(c.amount);
        // The initial bound counted both alternatives of a twin. Keep the original
        // contribution here even when earlier taps have taken some of its members.
        let remaining = remaining - u64::from(c.count()) * amount;
        let max_taps = if c.is_alternative() && !self.tap_alternatives {
            0
        } else {
            u64::from(avail).min(self.cost.exact_total - must)
        };
        let base_len = ch.plain.len();
        for n in 0..=max_taps {
            // Test the total before enumerating color assignments for this many taps.
            let more = have_max + n * amount;
            if more + remaining < self.least_made {
                continue;
            }
            let n_u8 = u8::try_from(n).expect("fits u8");
            ch.taps[ci] += n_u8;
            if n > 0
                && self.wastes.is_some_and(|wastes| {
                    wastes.all_wasteful(&ch.taps, &ch.extra_used, ch.rem_used)
                })
            {
                // Tapping more of this class would be as wasteful.
                ch.taps[ci] -= n_u8;
                break;
            }
            let ci_u8 = u8::try_from(ci).expect("fits u8");
            let keep_going = choose_class_colors(ci_u8, c.kinds, 0, n_u8, ch, &mut |ch| {
                self.walk(pos + 1, must + n, more, remaining, n > 0, ch, f)
            });
            ch.plain.truncate(base_len);
            ch.taps[ci] -= n_u8;
            if !keep_going {
                return false;
            }
        }
        true
    }

    /// The unrestricted pool made by `ch`, if it fits in the layout and all the mana
    /// chosen (including restricted mana) pays the cost.
    fn paying_pool(&self, ch: &Chosen<L>) -> Option<[L::Mana; KINDS]> {
        let pool = unrestricted(self.pool, self.sources, ch)?;
        let memory = self.sources.has_memory();
        if !self.cost.doublers.is_empty() {
            let mut by_kind = pool.map(vellum_kernel::UnsignedNumber::to_u64);
            if memory {
                for (kinds, count) in restricted_units(self.sources, ch, &[0; KINDS]).nonempty() {
                    let count = count.to_i64().unsigned_abs();
                    for (k, slot) in by_kind.iter_mut().enumerate() {
                        if kinds & (1 << k) != 0 {
                            *slot = slot.saturating_add(count);
                        }
                    }
                }
            }
            let total: u64 = by_kind.iter().copied().fold(0, u64::saturating_add);
            if total < self.least_made {
                return None;
            }
            for (k, &need) in self.cost.cost_symbols.iter().enumerate() {
                if need == 0 {
                    continue;
                }
                let factor = self
                    .cost
                    .doublers
                    .iter()
                    .filter(|&&(mask, ..)| mask & (1 << k) != 0)
                    .fold(1u64, |acc, &(_, mult, _)| {
                        acc.saturating_mul(1u64.saturating_add(mult))
                    });
                if by_kind[k].saturating_mul(factor) < need {
                    return None;
                }
            }
            return Some(pool);
        }
        if !memory && self.cost.minimum_symbols.hybrid.is_empty() {
            let enough_colors = pool
                .iter()
                .zip(self.cost.minimum_symbols.symbols)
                .all(|(n, need)| n.to_u64() >= need);
            let total: u64 = pool.iter().fold(0u64, |a, n| a.saturating_add(n.to_u64()));
            return (enough_colors && total >= self.cost.exact_total).then_some(pool);
        }
        let mut units = if memory {
            restricted_units(self.sources, ch, &[0; KINDS])
        } else {
            RichSupply::NONE
        };
        for (k, &n) in pool.iter().enumerate() {
            if !n.is_zero() {
                units.add(1 << k, n.to_i64());
            }
        }
        (units.total() >= self.cost.exact_total && units.pays(self.cost.minimum_symbols))
            .then_some(pool)
    }
}

/// `pool` and the mana `ch` chose that may pay a price, by kind: `None` where one kind is more
/// than the layout holds.
pub(super) fn unrestricted<L: Layout>(
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    ch: &Chosen<L>,
) -> Option<[L::Mana; KINDS]> {
    let classes = sources.classes();
    let mut made = pool;
    for &(ci, color) in &ch.plain {
        let c = &classes[usize::from(ci)];
        if !c.is_restricted() {
            made[usize::from(color)] = made[usize::from(color)].checked_add(c.amount.into())?;
        }
    }
    for step in &ch.steps {
        for (k, &n) in step.made.iter().enumerate() {
            made[k] = made[k].checked_add(n)?;
        }
    }
    Some(made)
}

/// A plan records how much restricted mana it spent from activation steps separately
/// from the remembered mana and plain sources it chose.
#[derive(Clone, Copy)]
enum RestrictedOrigin {
    RememberedOrPlain,
    Step,
}

/// Visit the same restricted mana when testing a plan and when paying its cost.
/// Order matters because a unit can pay a matching symbol or a generic one. Without `colored`,
/// the mana of `ch` that can't pay generic mana is left out ([`super::super::colored`]).
fn each_restricted<L: Layout>(
    sources: &Sources<L>,
    ch: &Chosen<L>,
    extra_restricted: &[u32; KINDS],
    colored: bool,
    mut visit: impl FnMut(RestrictedOrigin, usize, u64),
) {
    let left_out = if colored {
        0
    } else {
        sources.colored_entries()
    };
    let spent = ch.rem_used & !left_out;
    for (ri, &(_, kind, _)) in sources.remembered().iter().enumerate() {
        if spent & (1 << ri) != 0 {
            visit(RestrictedOrigin::RememberedOrPlain, usize::from(kind), 1);
        }
    }
    for &(ci, color) in &ch.plain {
        let c = &sources.classes()[usize::from(ci)];
        if c.is_restricted() {
            visit(
                RestrictedOrigin::RememberedOrPlain,
                usize::from(color),
                c.amount.into(),
            );
        }
    }
    for step in &ch.steps {
        let extra = &sources.extras[usize::from(step.extra)];
        if !colored && extra.activations[step.activation].colored {
            continue;
        }
        for (k, &n) in step.restricted_made.iter().enumerate() {
            if !n.is_zero() {
                visit(RestrictedOrigin::Step, k, n.to_u64());
            }
        }
    }
    for (k, &n) in extra_restricted.iter().enumerate() {
        if n != 0 {
            visit(RestrictedOrigin::Step, k, n.into());
        }
    }
}

/// Mana available only for the final cost, including what the priced steps produced.
pub(super) fn restricted_units<L: Layout>(
    sources: &Sources<L>,
    ch: &Chosen<L>,
    extra_restricted: &[u32; KINDS],
) -> RichSupply {
    let mut units = RichSupply::NONE;
    each_restricted(sources, ch, extra_restricted, true, |_, kind, amount| {
        units.add(1 << kind, amount.to_i64());
    });
    units
}

/// Returns the unpaid cost and how much restricted mana the activation steps spent, but for the
/// mana that can't pay generic mana, whose share of the cost is paid before.
pub(super) fn after_restricted<L: Layout>(
    mut cost: ManaCost<u64, u64>,
    sources: &Sources<L>,
    ch: &Chosen<L>,
    extra_restricted: &[u32; KINDS],
) -> (ManaCost<u64, u64>, [u32; KINDS]) {
    let mut step_spend = [0u32; KINDS];
    each_restricted(
        sources,
        ch,
        extra_restricted,
        false,
        |origin, kind, amount| {
            for _ in 0..amount {
                // Once a unit pays nothing, no more of this kind can help.
                if !pay_unit(&mut cost, kind) {
                    break;
                }
                if matches!(origin, RestrictedOrigin::Step) {
                    step_spend[kind] += 1;
                }
            }
        },
    );
    (cost, step_spend)
}

/// [`after_restricted`] for a payment that pays the rest from `pool`. A restricted unit pays
/// the first hybrid symbol with a half of its color, which may leave two symbols to the one
/// other source of a color. Where `pool` doesn't pay that rest, each hybrid symbol is tried as
/// either of its colors (see [CR 107.4e]): "Each one represents a cost that can be paid in one of
/// two ways". Returns the first split that `pool` pays, else the first one.
///
/// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
pub(super) fn after_restricted_for<L: Layout>(
    cost: ManaCost<u64, u64>,
    sources: &Sources<L>,
    ch: &Chosen<L>,
    extra_restricted: &[u32; KINDS],
    pool: [L::Mana; KINDS],
) -> (ManaCost<u64, u64>, [u32; KINDS]) {
    let first = after_restricted(cost, sources, ch, extra_restricted);
    if exact_concrete_spend::<L::Mana>(pool, first.0).is_some() {
        return first;
    }
    let Some((colors, _)) = cost.hybrid.pairs().next() else {
        return first;
    };
    let hybrid = cost.hybrid.without_one(colors);
    for kind in (0..KINDS).filter(|&k| colors & (1 << k) != 0) {
        let mut way = ManaCost { hybrid, ..cost };
        way.symbols[kind] += 1;
        let split = after_restricted_for(way, sources, ch, extra_restricted, pool);
        if exact_concrete_spend::<L::Mana>(pool, split.0).is_some() {
            return split;
        }
    }
    first
}

fn avail_class<L: Layout>(sources: &Sources<L>, taps: &Taps<L>, i: usize) -> u8 {
    let c = &sources.classes()[i];
    let twin_taps = c.twin().map_or(0, |tw| taps[usize::from(tw)]);
    // Remaining untapped sources in this class; saturating at 0 means none left.
    c.count().saturating_sub(taps[i]).saturating_sub(twin_taps)
}

/// Calls `f` with each way of choosing the colors of `left` more members of class `ci`, which
/// makes `kinds`, among kinds `from` onward, pushed onto `ch.plain`.
fn choose_class_colors<L: Layout>(
    ci: u8,
    kinds: u8,
    from: usize,
    left: u8,
    ch: &mut Chosen<L>,
    f: &mut dyn FnMut(&mut Chosen<L>) -> bool,
) -> bool {
    if left == 0 {
        return f(ch);
    }
    let base = ch.plain.len();
    for k in from..KINDS {
        if kinds & (1 << k) == 0 {
            continue;
        }
        let rest_mask = kinds & !((1u8 << (k + 1)).wrapping_sub(1));
        let min_n = if rest_mask == 0 { left } else { 0 };
        let color = u8::try_from(k).expect("fits u8");
        for n in (min_n..=left).rev() {
            ch.plain
                .extend(std::iter::repeat_n((ci, color), usize::from(n)));
            let cont = if n == left {
                f(ch)
            } else {
                choose_class_colors(ci, kinds, k + 1, left - n, ch, f)
            };
            ch.plain.truncate(base);
            if !cont {
                return false;
            }
        }
        return true;
    }
    true
}

/// Calls `f` with each way of choosing the outcomes of `left` more members of `fr`, among its
/// outcomes `from` onward, each tapping the first unused member, pushed onto `ch.steps`.
fn choose_outcomes<L: Layout>(
    sources: &Sources<L>,
    fr: &Free<L::Mana>,
    from: usize,
    left: u64,
    ch: &mut Chosen<L>,
    f: &mut dyn FnMut(&mut Chosen<L>) -> bool,
) -> bool {
    if left == 0 {
        return f(ch);
    }
    let Some(&(made, restricted_made, _)) = fr.outcomes.get(from) else {
        return true;
    };
    let min_n = if from + 1 == fr.outcomes.len() {
        left
    } else {
        0
    };
    // Take the first unused members in order. Every tap from the same extra class
    // uses the same activation, so it can add its steps together.
    let base = ch.steps.len();
    let used_before = ch.extra_used.clone();
    let mut unassigned = left;
    for &(extra, ref acts) in &fr.members {
        let ei = usize::from(extra);
        let used = &mut ch.extra_used[ei];
        let count = unassigned.min(u64::from(sources.extras[ei].count - *used));
        if count == 0 {
            continue;
        }
        let count_u8 = u8::try_from(count).expect("fits u8");
        *used += count_u8;
        ch.steps.extend(std::iter::repeat_n(
            Step {
                extra,
                activation: acts[from],
                price_spend: [0; KINDS],
                made,
                restricted_made,
            },
            usize::from(count_u8),
        ));
        unassigned -= count;
        if unassigned == 0 {
            break;
        }
    }
    debug_assert_eq!(unassigned, 0, "enough unused members");
    // Remove one tap between branches to reuse their shared prefix.
    let mut n = left;
    loop {
        let cont = if n == left {
            f(ch)
        } else {
            choose_outcomes(sources, fr, from + 1, left - n, ch, f)
        };
        if !cont || n == min_n {
            ch.steps.truncate(base);
            ch.extra_used = used_before;
            return cont;
        }
        let step = ch.steps.pop().expect("one step between consecutive counts");
        ch.extra_used[usize::from(step.extra)] -= 1;
        n -= 1;
    }
}
