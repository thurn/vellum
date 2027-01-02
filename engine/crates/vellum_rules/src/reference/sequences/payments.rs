//! Pool price payments and unspent-mana doubling for the sequence reference solver.
//!
//! Implements: none. Helpers for the brute-force sequence reference solver in `reference::sequences`.

use std::collections::BTreeSet;

use crate::card::ManaCost;

use super::super::{UNITS, reference_pays};

/// What is left of `pool`, a sorted list of units, after each way of paying `price` from it:
/// every choice of as many units as the price takes that pays it, each choice of how many units
/// of each set of kinds once.
pub(in crate::reference) fn payments(pool: &[u8], price: ManaCost) -> Vec<Vec<u8>> {
    let total = usize::try_from(price.total(0)).expect("a price fits a usize");
    if total == 0 {
        return vec![pool.to_vec()];
    }
    let mut kinds: Vec<(u8, usize)> = Vec::new();
    for &unit in pool {
        match kinds.last_mut() {
            Some((last, n)) if *last == unit => *n += 1,
            _ => kinds.push((unit, 1)),
        }
    }
    let mut out = Vec::new();
    let mut counts = vec![0; kinds.len()];
    choose(&kinds, 0, total, &mut counts, &mut |counts| {
        let spent: Vec<u8> = (kinds.iter().zip(counts))
            .flat_map(|(&(unit, _), &n)| std::iter::repeat_n(unit, n))
            .collect();
        if reference_pays(&spent, price) {
            let left = (kinds.iter().zip(counts))
                .flat_map(|(&(unit, have), &n)| std::iter::repeat_n(unit, have - n))
                .collect();
            out.push(left);
        }
    });
    out
}

/// Calls `each` with every way of taking `left` units from the sets of kinds of `kinds` from
/// the one at `at` on, as a count for each set.
fn choose(
    kinds: &[(u8, usize)],
    at: usize,
    left: usize,
    counts: &mut Vec<usize>,
    each: &mut dyn FnMut(&[usize]),
) {
    if at == kinds.len() {
        if left == 0 {
            each(counts);
        }
        return;
    }
    for n in 0..=left.min(kinds[at].1) {
        counts[at] = n;
        choose(kinds, at + 1, left - n, counts, each);
    }
    counts[at] = 0;
}

/// Returns every `(unrestricted, restricted)` pool obtained by doubling each kind in `mask`
/// from `left` and `spare` (or just `[(left, spare)]` when `mask == 0`), splitting multi-color
/// units into single kinds before doubling. Returns `None` if the resulting pool exceeds
/// [`UNITS`] or branches too widely.
pub(super) fn doubled_outcomes(
    left: Vec<u8>,
    spare: &[u8],
    mask: u8,
    multiplier: usize,
) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    if mask == 0 {
        return Some(vec![(left, spare.to_vec())]);
    }
    let mut states: BTreeSet<(Vec<u8>, Vec<u8>)> = BTreeSet::from([(Vec::new(), Vec::new())]);
    let step = |states: BTreeSet<(Vec<u8>, Vec<u8>)>, unit: u8, is_spare: bool| -> Option<_> {
        let choices: Vec<u8> = if unit & mask == 0 || unit.is_power_of_two() {
            vec![unit]
        } else {
            (0..6)
                .map(|k| 1u8 << k)
                .filter(|&b| unit & b != 0)
                .collect()
        };
        let mut next = BTreeSet::new();
        for (u, r) in states {
            for &choice in &choices {
                let mut nu = u.clone();
                let mut nr = r.clone();
                if is_spare {
                    nr.push(choice);
                } else {
                    nu.push(choice);
                }
                if choice & mask != 0 {
                    nu.extend(std::iter::repeat_n(choice, multiplier));
                }
                if nu.len() + nr.len() > UNITS {
                    return None;
                }
                vellum_kernel::sorting::sort(&mut nu);
                vellum_kernel::sorting::sort(&mut nr);
                next.insert((nu, nr));
                if next.len() > 256 {
                    return None;
                }
            }
        }
        Some(next)
    };
    for unit in left {
        states = step(states, unit, false)?;
    }
    for &unit in spare {
        states = step(states, unit, true)?;
    }
    Some(states.into_iter().collect())
}
