//! The ways to pay the price of a mana ability from units of mana that may each be of several kinds.
//!
//! Implements: none. Enumerates payments for the searches of `mana::rich`.

use vellum_kernel::Number;

use super::super::units::Units;
use crate::card::ManaCost;
use crate::fixed::Full;

pub(super) fn each_units_payment<N: Number>(
    pool: &Units<N>,
    price: ManaCost,
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    each_payment(pool, price, false, f)
}

/// [`each_units_payment`] for a search that asks only whether some payment leads on to paying
/// the cost, as [`super::pays_dfs`] does. Of the ways to pay a price with only generic mana, it calls
/// `f` only with those that spend no unit while a unit of fewer kinds is left: spending the
/// unit of fewer kinds instead leaves a pool that pays whatever the other pool pays, since a
/// unit of more kinds can pay any symbol one of fewer kinds can. With Yavimaya, Cradle of
/// Growth making every land a Forest, the lands' units are of several sets of kinds, and the
/// price of a priced mana ability such as Talon Gates of Madara's {1} could otherwise be paid
/// from each of them in turn.
pub(super) fn each_least_units_payment<N: Number>(
    pool: &Units<N>,
    price: ManaCost,
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    each_payment(pool, price, super::prune::generic_only(price), f)
}

fn each_payment<N: Number>(
    pool: &Units<N>,
    price: ManaCost,
    least: bool,
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let total = u32::try_from(price.total(0)).expect("printed price fits in u32");
    if total == 0 {
        return f(*pool);
    }
    let buckets: Vec<(u8, N)> = pool.nonempty().collect();
    let mut counts = vec![N::ZERO; buckets.len()];
    let payment = Payment {
        buckets: &buckets,
        price,
        pool,
        least,
    };
    choose_units_payment(&payment, 0, total, &mut counts, f)
}

/// What [`choose_units_payment`] chooses from: the units of `pool` by set of kinds, in
/// increasing order of the sets, so that every subset of a set comes before it. `least`: spend
/// no unit of a set while a unit of a subset of it is left ([`each_least_units_payment`]).
struct Payment<'a, N: Number> {
    buckets: &'a [(u8, N)],
    price: ManaCost,
    pool: &'a Units<N>,
    least: bool,
}

fn choose_units_payment<N: Number>(
    payment: &Payment<'_, N>,
    at: usize,
    left: u32,
    counts: &mut [N],
    f: &mut dyn FnMut(Units<N>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let buckets = payment.buckets;
    if left == 0 {
        let mut spent = Units::<N>::NONE;
        for (&(kinds, _), &n) in buckets.iter().zip(counts.iter()) {
            if !n.is_zero() {
                spent.add(kinds, n);
            }
        }
        if !spent.pays(payment.price) {
            return Ok(true);
        }
        let mut rem = *payment.pool;
        for (&(kinds, _), &n) in buckets.iter().zip(counts.iter()) {
            if !n.is_zero() {
                rem.take(kinds, n);
            }
        }
        return f(rem);
    }
    if at == buckets.len() {
        return Ok(true);
    }
    let (kinds, avail) = buckets[at];
    let subset_left = payment.least
        && buckets[..at]
            .iter()
            .zip(counts.iter())
            .any(|(&(sub, n), &spent)| sub & kinds == sub && spent < n);
    let avail = if subset_left {
        0
    } else {
        avail.to_i64().unsigned_abs()
    };
    let max_take = u32::try_from(avail.min(left.into())).expect("bounded by the cost");
    // A search for any payment that leads on tries the units of fewest kinds first, which most
    // often leave the pool that pays: the order decides only how soon it finds one.
    let order = |n: u32| if payment.least { max_take - n } else { n };
    for n in (0..=max_take).map(order) {
        counts[at] = N::try_from_i64(n.into()).expect("bounded by the mana bucket");
        if !choose_units_payment(payment, at + 1, left - n, counts, f)? {
            counts[at] = N::ZERO;
            return Ok(false);
        }
    }
    counts[at] = N::ZERO;
    Ok(true)
}
