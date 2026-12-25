//! A stable sort for lists that are nearly always short, which costs little to compile.
//!
//! Implements: none. A list algorithm for the rules crates.
//!
//! The standard library's stable sort is about 8 KB of machine code, compiled again for every
//! closure it is called with and for both layouts. The rules sort in dozens of places, few of
//! them on the search's main path, so there this one is used instead. Its long case is compiled
//! once in all.

use std::cmp::Ordering;

/// The most items [`by`] sorts by insertion, as the standard library does too.
const SHORT: usize = 20;

/// Sorts `items` by `key`, keeping the order of items whose keys are equal, as
/// [`slice::sort_by_key`] does.
#[inline]
pub fn by_key<T, K: Ord>(items: &mut [T], mut key: impl FnMut(&T) -> K) {
    by(items, |a, b| key(a).cmp(&key(b)));
}

/// Sorts `items`, as [`slice::sort`] does.
#[inline]
pub fn sort<T: Ord>(items: &mut [T]) {
    by(items, T::cmp);
}

/// Sorts `items` as `compare` orders them, keeping the order of equal ones, as
/// [`slice::sort_by`] does.
pub fn by<T>(items: &mut [T], mut compare: impl FnMut(&T, &T) -> Ordering) {
    if items.len() <= SHORT {
        for end in 1..items.len() {
            let mut at = end;
            while at > 0 && compare(&items[at], &items[at - 1]).is_lt() {
                items.swap(at, at - 1);
                at -= 1;
            }
        }
        return;
    }
    let order = sorted_places(items.len(), &mut |a, b| compare(&items[a], &items[b]));
    for place in 0..items.len() {
        // The item for this place, or where the swaps for earlier places have moved it.
        let mut from = order[place];
        while from < place {
            from = order[from];
        }
        items.swap(place, from);
    }
}

/// The places `0..len` in the stable order `compare` gives the items there.
#[inline(never)]
fn sorted_places(len: usize, compare: &mut dyn FnMut(usize, usize) -> Ordering) -> Vec<usize> {
    let mut places: Vec<usize> = (0..len).collect();
    places.sort_by(|&a, &b| compare(a, b));
    places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_as_the_standard_library_does() {
        // A linear congruential generator: many equal keys, in no order.
        let mut n = 1u32;
        for len in 0..70usize {
            let mut items: Vec<(u32, usize)> = (0..len)
                .map(|place| {
                    n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    ((n >> 16) % 8, place)
                })
                .collect();
            let mut expected = items.clone();
            expected.sort_by_key(|item| item.0);
            by_key(&mut items, |item| item.0);
            assert_eq!(items, expected, "{len} items");
        }
    }
}
