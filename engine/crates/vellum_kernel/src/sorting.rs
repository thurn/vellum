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

/// The most items [`by`] sorts without a heap allocation. The rules' queues of objects hold no
/// more, and a game on the hot path allocates nothing.
const ON_STACK: usize = 128;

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
    let mut compare = |a: usize, b: usize| compare(&items[a], &items[b]);
    if items.len() <= ON_STACK {
        let mut places = [0; ON_STACK];
        let places = &mut places[..items.len()];
        sort_places(places, &mut compare);
        arrange(items, places);
    } else {
        let mut places = vec![0; items.len()];
        sort_places(&mut places, &mut compare);
        arrange(items, &places);
    }
}

/// Fills `places` with `0..places.len()`, in the stable order `compare` gives the items there.
/// The standard library's sort takes its scratch space for this few places from the stack.
#[inline(never)]
fn sort_places(places: &mut [usize], compare: &mut dyn FnMut(usize, usize) -> Ordering) {
    for (place, at) in places.iter_mut().enumerate() {
        *at = place;
    }
    places.sort_by(|&a, &b| compare(a, b));
}

/// Moves to each place of `items` the item `order` names there.
fn arrange<T>(items: &mut [T], order: &[usize]) {
    for place in 0..items.len() {
        // The item for this place, or where the swaps for earlier places have moved it.
        let mut from = order[place];
        while from < place {
            from = order[from];
        }
        items.swap(place, from);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_as_the_standard_library_does() {
        // A linear congruential generator: many equal keys, in no order.
        let mut n = 1u32;
        for len in 0..200usize {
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
