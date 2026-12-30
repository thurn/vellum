//! Payability for free mana activations, without enumerating complete mana pools.
//!
//! Implements: none. Counts mana for the payability check in `mana::rich`.

use vellum_card::mana::{HybridCounts as _, ManaColor, SymbolCount};
use vellum_kernel::{Number, UnsignedNumber};

use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::{Layout, Table};

use super::super::colors::pay_hybrids;
use super::super::sources::Sources;
use super::super::units::symbol_kinds;
use super::super::{KINDS, Taps, amounts_pay};
use super::{Extra, RichSupply};

/// Per-color bounds shared by payability checks on the same class of sources.
#[derive(Clone, Debug)]
pub(super) struct FreeCapacity {
    /// The most mana of each kind, taking all possible activations into account.
    by_kind: [u64; KINDS],
    /// Kinds whose maximum is attainable by an activation that also makes the most total mana.
    simultaneous: u8,
    /// All activations produce the same total, regardless of which colors they make.
    fixed_total: bool,
}

impl FreeCapacity {
    fn of<L: Layout>(extra: &Extra<L>) -> Option<Self> {
        if extra.bound || extra.ordered {
            return None;
        }
        // The general path checks whether mana produced fits in the layout.
        L::Mana::try_from_i64(extra.most.try_into().ok()?)?;
        let mut by_kind = [0u64; KINDS];
        let mut with_most = [0u64; KINDS];
        let mut fixed_total = true;
        for act in extra.activations.iter().filter(|act| !act.fewer) {
            if !act.price.is_zero() {
                return None;
            }
            let makes_most = act.total_mana() == extra.most;
            fixed_total &= makes_most;
            let mut available = act.reserved.map(u64::from);
            let mut own = 0;
            for (i, term) in act.terms().iter().enumerate() {
                let mut kinds = term.kinds;
                while kinds != 0 {
                    let k = kinds.trailing_zeros() as usize;
                    available[k] = available[k].saturating_add(term.amount.to_u64());
                    kinds &= kinds - 1;
                }
                if i < usize::from(act.own_term_count) {
                    own |= term.kinds;
                }
            }
            // A type-produced trigger can make a kind if the activation can make that
            // kind itself (see CR 106.12a).
            for (k, mut amount) in available.into_iter().enumerate() {
                if own & (1 << k) != 0 {
                    amount = amount.saturating_add(act.type_produced.to_u64());
                }
                by_kind[k] = by_kind[k].max(amount);
                if makes_most {
                    with_most[k] = with_most[k].max(amount);
                }
            }
        }
        let simultaneous = by_kind
            .iter()
            .zip(with_most)
            .enumerate()
            .fold(0, |mask, (k, (&a, b))| mask | (u8::from(a == b) << k));
        Some(Self {
            by_kind,
            simultaneous,
            fixed_total,
        })
    }
}

/// Payability with free mana and ordinary mana symbols. With one required kind, a source
/// only needs to maximize that kind and its total together. With two kinds and fixed totals,
/// only the possible color allocations matter.
pub(super) fn pays_with_free_sources<L: Layout>(
    base: &RichSupply,
    restricted: &RichSupply,
    extras: &[Extra<L>],
    used: &Taps<L>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Option<bool> {
    if !cost.hybrid.is_empty() {
        return None;
    }
    let kinds = symbol_kinds(cost);
    if kinds.count_ones() == 2 {
        return two_kinds(base, restricted, extras, used, cost, kinds);
    }
    if kinds.count_ones() > 1 {
        return None;
    }
    let mut total = 0;
    let mut matching = 0;
    for (available, amount) in base.nonempty().chain(restricted.nonempty()) {
        let amount = amount.to_i64().unsigned_abs();
        total += amount;
        if available & kinds != 0 {
            matching += amount;
        }
    }
    let kind = (kinds != 0).then(|| kinds.trailing_zeros() as usize);
    for (extra, &used) in extras.iter().zip(used.as_slice()) {
        // Already used sources only contribute the mana in the pool.
        let left = extra.count.saturating_sub(used);
        if left == 0 {
            continue;
        }
        let (most, preferred) = mono_capacity(extra, kind, kinds)?;
        total += u64::from(left) * most;
        matching += u64::from(left) * preferred;
    }
    let required = kind.map_or(0, |k| cost.symbols[k].into());
    Some(total >= cost.total(0) && matching >= required)
}

/// With two kinds and fixed total mana, store the best supply of the second kind for each
/// possible count of the first. A larger second count always covers at least as much mana.
/// The table only needs rows up to the number of first-kind symbols in the cost.
fn two_kinds<L: Layout>(
    base: &RichSupply,
    restricted: &RichSupply,
    extras: &[Extra<L>],
    used: &Taps<L>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    kinds: u8,
) -> Option<bool> {
    let mut first = kinds.trailing_zeros() as usize;
    let mut second = (kinds & (kinds - 1)).trailing_zeros() as usize;
    if cost.symbols[first] > cost.symbols[second] {
        std::mem::swap(&mut first, &mut second);
    }
    let first_bit = 1 << first;
    let second_bit = 1 << second;
    let mut needed_first = cost.symbols[first].into();
    let mut needed_second = cost.symbols[second].into();
    let mut flexible = 0;
    let mut total = 0;
    for (available, amount) in base.nonempty().chain(restricted.nonempty()) {
        let amount = amount.to_i64().unsigned_abs();
        total += amount;
        let relevant = available & kinds;
        if relevant == first_bit {
            needed_first = needed_first.saturating_sub(amount);
        } else if relevant == second_bit {
            needed_second = needed_second.saturating_sub(amount);
        } else if relevant == kinds {
            flexible += amount;
        }
    }
    // Credit the best assignment of a class that contributes to just one required kind.
    // Its choice has no effect on the other kind or the class's total.
    let mut choices = 0u16;
    let mut most_first = 0;
    let mut most_second = 0;
    for (i, (extra, &used)) in extras.iter().zip(used.as_slice()).enumerate() {
        let left = u64::from(extra.count.saturating_sub(used));
        if left == 0 {
            continue;
        }
        let capacity = extra
            .free
            .get_or_init(|| FreeCapacity::of(extra))
            .as_ref()?;
        if !capacity.fixed_total {
            return None;
        }
        total += left * extra.most;
        if capacity.by_kind[second] == 0 {
            needed_first = needed_first.saturating_sub(left * capacity.by_kind[first]);
        } else if capacity.by_kind[first] == 0 {
            needed_second = needed_second.saturating_sub(left * capacity.by_kind[second]);
        } else if i >= u16::BITS as usize {
            return None;
        } else {
            choices |= 1 << i;
            most_first += left * capacity.by_kind[first];
            most_second += left * capacity.by_kind[second];
        }
    }
    if total < cost.total(0) {
        return Some(false);
    }
    if needed_first + needed_second <= flexible {
        return Some(true);
    }
    if needed_first > most_first + flexible || needed_second > most_second + flexible {
        return Some(false);
    }
    if needed_first == 0 || needed_second == 0 {
        return Some(true);
    }

    allocate_two(
        extras,
        used,
        choices,
        [first, second],
        [needed_first, needed_second],
        flexible,
    )
}

/// Tries the remaining allocations between two kinds after crediting the mana
/// whose choice cannot affect both kinds.
fn allocate_two<L: Layout>(
    extras: &[Extra<L>],
    used: &Taps<L>,
    mut choices: u16,
    [first, second]: [usize; 2],
    [needed_first, needed_second]: [u64; 2],
    flexible: u64,
) -> Option<bool> {
    const ROWS: usize = 16;
    let first_cap = usize::try_from(needed_first).ok().filter(|&n| n < ROWS)?;
    let second_cap = i16::try_from(needed_second).ok()?;
    let mut best = [-1i16; ROWS];
    best[0] = 0;
    while choices != 0 {
        let i = choices.trailing_zeros() as usize;
        choices &= choices - 1;
        let extra = &extras[i];
        let left = extra.count.saturating_sub(used[i]);
        let mut made = [-1i16; ROWS];
        for outcome in extra.outcomes().ok()? {
            let amount = |i: usize| {
                outcome.unrestricted[i]
                    .to_u64()
                    .saturating_add(outcome.restricted[i].to_u64())
            };
            let a = usize::try_from(amount(first).min(needed_first)).expect("at most 15");
            let b = i16::try_from(amount(second).min(needed_second)).expect("at most 255");
            made[a] = made[a].max(b);
        }
        for _ in 0..left {
            let mut next = [-1i16; ROWS];
            for (i, &b) in best[..=first_cap]
                .iter()
                .enumerate()
                .filter(|&(_, &b)| b >= 0)
            {
                for (j, &add) in made[..=first_cap]
                    .iter()
                    .enumerate()
                    .filter(|&(_, &add)| add >= 0)
                {
                    let k = (i + j).min(first_cap);
                    next[k] = next[k].max((b + add).min(second_cap));
                }
            }
            best = next;
        }
    }
    Some(best[..=first_cap].iter().enumerate().any(|(i, &b)| {
        u64::try_from(b).is_ok_and(|b| (needed_first - i as u64) + (needed_second - b) <= flexible)
    }))
}

/// Whether a plan using only free sources with independent contributions could pay with one
/// fewer tap. With one required kind, a class can contribute its two maxima together or we
/// defer to the general payability check.
pub(super) fn wasteful_with_free_sources<L: Layout>(
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    taps: &Taps<L>,
    extra_used: &Taps<L>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Option<bool> {
    if !cost.hybrid.is_empty() {
        return None;
    }
    let kinds = symbol_kinds(cost);
    if kinds.count_ones() > 1 {
        return None;
    }
    let kind = (kinds != 0).then(|| kinds.trailing_zeros() as usize);
    let plain = sources
        .classes()
        .iter()
        .zip(taps.as_slice())
        .filter_map(|(class, &n)| {
            if n == 0 {
                return None;
            }
            let total = u64::from(class.amount);
            let matching = if class.kinds & kinds != 0 { total } else { 0 };
            Some((n, (total, matching)))
        });
    let extras = sources
        .extras
        .iter()
        .zip(extra_used.as_slice())
        .filter_map(|(extra, &n)| {
            if n == 0 {
                return None;
            }
            Some((n, mono_capacity(extra, kind, kinds)))
        });
    let mut contributions = plain.map(|(n, made)| (n, Some(made))).chain(extras);
    let mut total: u64 = pool.iter().fold(0u64, |a, n| a.saturating_add(n.to_u64()));
    let mut matching = kind.map_or(0, |k| pool[k].to_u64());
    for (n, made) in contributions.clone() {
        let (most, preferred) = made?;
        total += u64::from(n) * most;
        matching += u64::from(n) * preferred;
    }
    let required = kind.map_or(0, |k| cost.symbols[k].into());
    let (Some(surplus), Some(extra_kind)) = (
        total.checked_sub(cost.total(0)),
        matching.checked_sub(required),
    ) else {
        return Some(false);
    };
    Some(contributions.any(|(_, made)| {
        made.is_some_and(|(total, matching)| total <= surplus && matching <= extra_kind)
    }))
}

fn mono_capacity<L: Layout>(
    extra: &Extra<L>,
    kind: Option<usize>,
    kinds: u8,
) -> Option<(u64, u64)> {
    let capacity = extra
        .free
        .get_or_init(|| FreeCapacity::of(extra))
        .as_ref()?;
    if kind.is_some() && capacity.simultaneous & kinds == 0 {
        return None;
    }
    Some((extra.most, kind.map_or(0, |k| capacity.by_kind[k])))
}

/// Enumerates concrete ways to pay `price` from `pool` alone.
pub(super) fn each_pool_payment<N: UnsignedNumber>(
    pool: [N; KINDS],
    price: ManaCost,
    f: &mut dyn FnMut([u32; KINDS], [N; KINDS]) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let total = u32::try_from(price.total(0)).expect("printed price fits in u32");
    if total == 0 {
        return f([0; KINDS], pool);
    }
    let mut spend = [0u32; KINDS];
    choose_pool_payment(pool, 0, total, price, &mut spend, f)
}

fn choose_pool_payment<N: UnsignedNumber>(
    pool: [N; KINDS],
    k: usize,
    left: u32,
    price: ManaCost,
    spend: &mut [u32; KINDS],
    f: &mut dyn FnMut([u32; KINDS], [N; KINDS]) -> Result<bool, Full>,
) -> Result<bool, Full> {
    if left == 0 {
        if !amounts_pay(*spend, price) {
            return Ok(true);
        }
        let mut after = pool;
        for (a, &s) in after.iter_mut().zip(spend.iter()) {
            *a -= N::try_from_i64(s.into()).expect("bounded by the pool");
        }
        return f(*spend, after);
    }
    if k == KINDS {
        return Ok(true);
    }
    let max_n = pool[k].to_u32_saturating().min(left);
    // Spend at least what the later kinds are too few to pay, which rules out no payment.
    let later =
        (pool[k + 1..].iter()).fold(0u32, |sum, n| sum.saturating_add(n.to_u32_saturating()));
    for n in (left.saturating_sub(later)..=max_n).rev() {
        spend[k] = n;
        if !choose_pool_payment(pool, k + 1, left - n, price, spend, f)? {
            spend[k] = 0;
            return Ok(false);
        }
    }
    spend[k] = 0;
    Ok(true)
}

/// The mana of each kind that pays `cost` from `avail`, generic mana from the first kinds left.
/// `None` where `avail` does not pay it.
pub(super) fn exact_concrete_spend<M: vellum_kernel::UnsignedNumber>(
    avail: [M; KINDS],
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> Option<[M; KINDS]> {
    let mut spend = [0u64; KINDS];
    let mut left = avail.map(vellum_kernel::UnsignedNumber::to_u64);
    for (k, &need) in cost.symbols.iter().enumerate() {
        let need = Into::<u64>::into(need);
        if left[k] < need {
            return None;
        }
        left[k] -= need;
        spend[k] += need;
    }
    if !cost.hybrid.is_empty() {
        // A cost has at most one entry for each of the ten pairs, so they fit on the stack.
        let mut hybrids = [(0u8, 0u64); vellum_card::Hybrid::PAIRS.len()];
        let mut count = 0;
        for pair in cost.hybrid.pairs() {
            hybrids[count] = pair;
            count += 1;
        }
        if !pay_hybrids(&hybrids[..count], 0, &mut left, &mut spend) {
            return None;
        }
    }
    // Generic mana takes colorless mana first, so that what is left floating is colored mana,
    // which pays more costs.
    let mut generic = cost.generic.to_u64();
    let colorless = ManaColor::Colorless as usize;
    for k in std::iter::once(colorless).chain((0..KINDS).filter(|&k| k != colorless)) {
        let take = left[k].min(generic);
        left[k] -= take;
        spend[k] += take;
        generic -= take;
    }
    if generic != 0 {
        return None;
    }
    let mut out = [M::ZERO; KINDS];
    for (dst, s) in out.iter_mut().zip(spend) {
        *dst = M::try_from_u64(s)?;
    }
    Some(out)
}
