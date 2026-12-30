//! The largest payable X, and the values that stand for all of them where there are too many.
//!
//! Implements: none. Searches numbers for the parent module.

use super::MAX_X_CAP;
use crate::decision::OPTIONS;
use crate::fixed::Full;

/// Finds the largest payable `x >= known_ok` via exponential search followed by binary search.
pub(super) fn find_max_x(
    known_ok: u64,
    mut can_pay: impl FnMut(u64) -> Result<bool, Full>,
) -> Result<u64, Full> {
    let mut lo = known_ok;
    let mut step = 64u64;
    let mut hi = loop {
        let next = lo.saturating_add(step).min(MAX_X_CAP);
        if next == lo {
            return Ok(lo);
        }
        if !can_pay(next)? {
            break next;
        }
        lo = next;
        if lo == MAX_X_CAP {
            return Ok(lo);
        }
        step = step.saturating_mul(2);
    };
    while lo + 1 < hi {
        let mid = lo + (hi - lo) / 2;
        if can_pay(mid)? {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

/// Compact sorted canonical set of at most `OPTIONS` (64) X values in `least..=max_x`:
/// `least..=32`, powers of 10 and powers of 2 up to `max_x`, `max_x / 2`, and `max_x`.
pub(super) fn canonical_x_values(least: u64, max_x: u64) -> Vec<u64> {
    debug_assert!(max_x >= least);
    let mut values = Vec::with_capacity(OPTIONS);
    let small_end = 32u64.min(max_x);
    if least <= small_end {
        values.extend(least..=small_end);
    } else {
        values.push(least);
    }
    let mut p10 = 100u64;
    while p10 < max_x {
        if p10 > small_end && p10 > least {
            values.push(p10);
        }
        let Some(next) = p10.checked_mul(10) else {
            break;
        };
        p10 = next;
    }
    let half = max_x / 2;
    if half > least && half < max_x {
        values.push(half);
    }
    if max_x > least {
        values.push(max_x);
    }
    vellum_kernel::sorting::sort(&mut values);
    values.dedup();

    let mut pow2 = Vec::new();
    let mut p2 = 64u64;
    while p2 < max_x {
        if p2 > small_end && p2 > least && values.binary_search(&p2).is_err() {
            pow2.push(p2);
        }
        let Some(next) = p2.checked_mul(2) else {
            break;
        };
        p2 = next;
    }
    let room = OPTIONS.saturating_sub(values.len());
    if pow2.len() <= room {
        values.extend(pow2);
    } else if room > 0 {
        for i in 0..room {
            let idx = i * pow2.len() / room;
            values.push(pow2[idx]);
        }
    }
    vellum_kernel::sorting::sort(&mut values);
    values.dedup();
    debug_assert!(values.len() <= OPTIONS);
    values
}

#[cfg(test)]
mod tests {
    use super::canonical_x_values;
    use crate::decision::OPTIONS;

    #[test]
    fn canonical_x_for_one_million_is_compact_and_complete() {
        let vals = canonical_x_values(0, 1_000_000);
        assert!(vals.len() <= OPTIONS);
        assert!(vals.windows(2).all(|w| w[0] < w[1]));
        for small in 0..=32 {
            assert!(vals.contains(&small));
        }
        for key in [64, 100, 1_000, 10_000, 100_000, 500_000, 1_000_000] {
            assert!(vals.contains(&key), "missing {key}");
        }
    }

    #[test]
    fn canonical_x_at_i64_max_stays_within_options_cap() {
        let max_x = i64::MAX as u64;
        let vals = canonical_x_values(0, max_x);
        assert!(vals.len() <= OPTIONS);
        assert!(vals.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(vals.first(), Some(&0));
        assert!(vals.contains(&(max_x / 2)));
        assert_eq!(vals.last(), Some(&max_x));
    }
}
