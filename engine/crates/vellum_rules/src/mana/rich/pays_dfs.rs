//! Whether some order of priced mana abilities pays a cost.
//!
//! Implements: none. Searches the orders of activations for the payability check of `mana::rich`.

use vellum_card::mana::{HybridCounts, SymbolCount};

use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::{Layout, Table as _};

use super::super::Taps;
use super::converted::Asked;
use super::{
    Extra, RichSupply, Searched, add_units, each_least_units_payment, exchanges, searched_units,
    unlimited,
};

/// Whether some order of activations of `extras` beyond those `used` pays `cost` from `pool` and
/// `restricted`, within `budget`.
pub(super) fn pays_dfs<L: Layout>(
    pool: &RichSupply,
    restricted: &RichSupply,
    used: Taps<L>,
    extras: &[Extra<L>],
    budget: unlimited::Budget,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    seen: &mut Searched,
) -> Result<bool, Full> {
    if add_units(pool, restricted).pays(cost) {
        return Ok(true);
    }
    if !seen.insert((
        used.as_slice().to_vec(),
        budget,
        searched_units(pool, restricted),
    )) {
        return Ok(false);
    }
    for (i, extra) in extras.iter().enumerate() {
        if used[i] >= extra.count {
            continue;
        }
        let mut next_used = used.clone();
        next_used[i] += 1;
        let exchanges = exchanges(extra);
        for act in extra.activations.iter().filter(|act| !act.fewer) {
            if !act.price.is_zero() && !pool.pays(act.price) {
                continue;
            }
            if act.x > 0 && !Asked::of(extras, cost).uses(act) {
                continue;
            }
            let left = budget.less(act.toll, act.damage, exchanges);
            let left = left.and_then(|b| b.exhausting(act.exhaust)?.starting(act.first));
            let Some(budget) = left else {
                continue;
            };
            let exhausted = each_least_units_payment(pool, act.price, &mut |left| {
                if act.doubles_unspent != 0 {
                    let cap = double_caps(cost, extras, &next_used, act.doubles_multiplier);
                    return each_doubled(
                        &left,
                        restricted,
                        act.doubles_unspent,
                        act.doubles_multiplier,
                        cap,
                        &mut |doubled_pool, doubled_res| {
                            act.each_units_split(
                                &doubled_pool,
                                &doubled_res,
                                &mut |next_pool, next_restricted| {
                                    Ok(!pays_dfs(
                                        &next_pool,
                                        &next_restricted,
                                        next_used.clone(),
                                        extras,
                                        budget,
                                        cost,
                                        seen,
                                    )?)
                                },
                            )
                        },
                    );
                }
                act.each_units_split(&left, restricted, &mut |next_pool, next_restricted| {
                    Ok(!pays_dfs(
                        &next_pool,
                        &next_restricted,
                        next_used.clone(),
                        extras,
                        budget,
                        cost,
                        seen,
                    )?)
                })
            })?;
            if !exhausted {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// For each kind, the most multi-color units that need to be assigned specifically to that kind
/// before doubling: any excess units only pay generic mana and are interchangeable.
fn double_caps<L: Layout>(
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    extras: &[Extra<L>],
    used: &Taps<L>,
    multiplier: u64,
) -> [i64; crate::mana::KINDS] {
    let mut need = [0u64; crate::mana::KINDS];
    for (k, slot) in need.iter_mut().enumerate() {
        *slot = cost.symbols[k].into();
    }
    for (kinds, count) in cost.hybrid.pairs() {
        for (k, slot) in need.iter_mut().enumerate() {
            if kinds & (1 << k) != 0 {
                *slot = slot.saturating_add(count);
            }
        }
    }
    for (extra, &u) in extras.iter().zip(used.as_slice()) {
        let left = u64::from(extra.count.saturating_sub(u));
        if left == 0 {
            continue;
        }
        let mut per_kind = [0u64; crate::mana::KINDS];
        for act in &extra.activations {
            for (k, slot) in per_kind.iter_mut().enumerate() {
                *slot = (*slot).max(u64::from(act.price.symbols[k]));
            }
            for (kinds, count) in act.price.hybrid.pairs() {
                for (k, slot) in per_kind.iter_mut().enumerate() {
                    if kinds & (1 << k) != 0 {
                        *slot = (*slot).max(u64::from(count));
                    }
                }
            }
        }
        for (slot, per) in need.iter_mut().zip(per_kind) {
            *slot = slot.saturating_add(per.saturating_mul(left));
        }
    }
    let factor = 1u64.saturating_add(multiplier).max(1);
    need.map(|n| i64::try_from(n.div_ceil(factor)).unwrap_or(i64::MAX))
}

/// Calls `f` with each `(pool, restricted)` obtained by doubling every kind in `mask` from
/// `pool` and `restricted`, assigning multi-color units to concrete kinds so a single dual
/// source cannot produce two different colors when doubled. Stops early when `f` returns `false`.
fn each_doubled(
    pool: &RichSupply,
    restricted: &RichSupply,
    mask: u8,
    multiplier: u64,
    cap: [i64; crate::mana::KINDS],
    f: &mut dyn FnMut(RichSupply, RichSupply) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let mult = i64::try_from(multiplier).unwrap_or(i64::MAX);
    let mut base_pool = RichSupply::NONE;
    let mut base_res = RichSupply::NONE;
    let mut multi: Vec<(u8, i64, bool)> = Vec::new();
    for (kinds, count) in pool.nonempty() {
        if kinds & mask == 0 {
            base_pool.add(kinds, count);
        } else if kinds.is_power_of_two() {
            base_pool.add(kinds, count.saturating_add(count.saturating_mul(mult)));
        } else {
            multi.push((kinds, count, false));
        }
    }
    for (kinds, count) in restricted.nonempty() {
        if kinds & mask == 0 {
            base_res.add(kinds, count);
        } else if kinds.is_power_of_two() {
            base_res.add(kinds, count);
            base_pool.add(kinds, count.saturating_mul(mult));
        } else {
            multi.push((kinds, count, true));
        }
    }
    assign_multi(&multi, 0, &base_pool, &base_res, mask, mult, cap, f)
}

#[allow(clippy::too_many_arguments)]
fn assign_multi(
    multi: &[(u8, i64, bool)],
    at: usize,
    pool: &RichSupply,
    res: &RichSupply,
    mask: u8,
    mult: i64,
    cap: [i64; crate::mana::KINDS],
    f: &mut dyn FnMut(RichSupply, RichSupply) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some(&(kinds, count, is_res)) = multi.get(at) else {
        return f(*pool, *res);
    };
    let dump = (0..crate::mana::KINDS)
        .find(|&k| kinds & mask & (1 << k) != 0)
        .unwrap_or_else(|| kinds.trailing_zeros() as usize);
    let mut colors = [0usize; crate::mana::KINDS];
    let mut len = 0;
    for (k, &cap_k) in cap.iter().enumerate() {
        if kinds & (1 << k) != 0 && k != dump && cap_k > 0 {
            colors[len] = k;
            len += 1;
        }
    }
    assign_colors(
        &colors[..len],
        dump,
        count,
        is_res,
        pool,
        res,
        mask,
        mult,
        cap,
        &mut |next_pool, next_res| {
            assign_multi(multi, at + 1, &next_pool, &next_res, mask, mult, cap, f)
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn assign_colors(
    colors: &[usize],
    dump: usize,
    left: i64,
    is_res: bool,
    pool: &RichSupply,
    res: &RichSupply,
    mask: u8,
    mult: i64,
    cap: [i64; crate::mana::KINDS],
    f: &mut dyn FnMut(RichSupply, RichSupply) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let Some((&k, rest)) = colors.split_first() else {
        let mut pool = *pool;
        let mut res = *res;
        if left > 0 {
            let bit = 1u8 << dump;
            if is_res {
                res.add(bit, left);
            } else {
                pool.add(bit, left);
            }
            if bit & mask != 0 {
                pool.add(bit, left.saturating_mul(mult));
            }
        }
        return f(pool, res);
    };
    let max = left.min(cap[k]);
    let bit = 1u8 << k;
    for n in 0..=max {
        let mut next_pool = *pool;
        let mut next_res = *res;
        if n > 0 {
            if is_res {
                next_res.add(bit, n);
            } else {
                next_pool.add(bit, n);
            }
            if bit & mask != 0 {
                next_pool.add(bit, n.saturating_mul(mult));
            }
        }
        if !assign_colors(
            rest,
            dump,
            left - n,
            is_res,
            &next_pool,
            &next_res,
            mask,
            mult,
            cap,
            f,
        )? {
            return Ok(false);
        }
    }
    Ok(true)
}
