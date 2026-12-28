//! The paths a check's input hash covers, held once for all the checks that share most of them.
//!
//! The checks of a family read the same files except for a few of their own: each check of a
//! card family reads its own card file and whatever the family's program is built from. Until
//! December 28, 2026 every check with a file of its own held a copy of the whole list. A family
//! with 26,000 card files and 1,100 shared paths then held 29 million paths, 5 GB, for each
//! tree it was keyed in, and landings in cloud containers were killed for using 13 GB.

use std::cmp::Ordering;
use std::iter::Peekable;
use std::slice::Iter;
use std::sync::Arc;

/// A sorted list in two sorted parts that hold no entry in common. Cloning it copies neither.
#[derive(Clone, Debug)]
pub struct InputList<T> {
    /// The entries that a group of checks has in common.
    shared: Arc<[T]>,
    /// The entries that this list has besides those.
    own: Arc<[T]>,
}

/// Which allocations a list reads. Lists with the same identity are equal while both live.
pub(crate) type Identity<T> = (*const [T], *const [T]);

impl<T: Ord> InputList<T> {
    /// `shared`, which is sorted, with `own` added. No entry of `own` is in `shared`.
    pub(super) fn new(shared: Arc<[T]>, mut own: Vec<T>) -> Self {
        debug_assert!(shared.is_sorted());
        own.sort();
        own.dedup();
        Self {
            shared,
            own: own.into(),
        }
    }

    pub(super) fn shared(&self) -> &Arc<[T]> {
        &self.shared
    }

    pub(super) fn own(&self) -> &[T] {
        &self.own
    }

    /// Every entry, in order.
    pub fn iter(&self) -> Entries<'_, T> {
        Entries {
            shared: self.shared.iter().peekable(),
            own: self.own.iter().peekable(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.shared.is_empty() && self.own.is_empty()
    }

    /// Whether the list holds the entry that `order` compares as equal.
    pub(crate) fn holds(&self, order: impl Fn(&T) -> Ordering) -> bool {
        self.shared.binary_search_by(&order).is_ok() || self.own.binary_search_by(&order).is_ok()
    }

    pub(crate) fn identity(&self) -> Identity<T> {
        (Arc::as_ptr(&self.shared), Arc::as_ptr(&self.own))
    }
}

impl<T: Ord + Clone> InputList<T> {
    #[must_use]
    pub fn to_vec(&self) -> Vec<T> {
        self.iter().cloned().collect()
    }
}

impl<T: Ord> From<Vec<T>> for InputList<T> {
    fn from(mut entries: Vec<T>) -> Self {
        entries.sort();
        entries.dedup();
        Self::new(entries.into(), Vec::new())
    }
}

impl<T: Ord> PartialEq for InputList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.identity() == other.identity() || self.iter().eq(other.iter())
    }
}

impl<T: Ord> Eq for InputList<T> {}

impl<'a, T: Ord> IntoIterator for &'a InputList<T> {
    type Item = &'a T;
    type IntoIter = Entries<'a, T>;

    fn into_iter(self) -> Entries<'a, T> {
        self.iter()
    }
}

/// The entries of an [`InputList`], in order.
#[derive(Clone, Debug)]
pub struct Entries<'a, T> {
    shared: Peekable<Iter<'a, T>>,
    own: Peekable<Iter<'a, T>>,
}

impl<'a, T: Ord> Iterator for Entries<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let Some(own) = self.own.peek() else {
            return self.shared.next();
        };
        self.shared
            .next_if(|shared| shared < own)
            .or_else(|| self.own.next())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(shared: &[&'static str], own: &[&'static str]) -> InputList<&'static str> {
        InputList::new(shared.into(), own.to_vec())
    }

    #[test]
    fn a_list_reads_as_one_sorted_list_however_it_is_divided() {
        let whole = InputList::from(vec!["d", "b", "a", "c", "b"]);
        assert_eq!(whole.to_vec(), ["a", "b", "c", "d"]);
        for (shared, own) in [
            (&["a", "b", "c", "d"][..], &[][..]),
            (&[], &["d", "c", "b", "a"]),
            (&["b", "c"], &["d", "a"]),
            (&["a", "d"], &["b", "c"]),
        ] {
            let divided = list(shared, own);
            assert_eq!(divided, whole);
            assert_eq!(divided.to_vec(), whole.to_vec());
            for entry in ["a", "b", "c", "d"] {
                assert!(divided.holds(|held| held.cmp(&entry)));
            }
            assert!(!divided.holds(|held| held.cmp(&"e")));
        }
        assert_ne!(list(&["a"], &["b"]), whole);
        assert!(list(&[], &[]).is_empty() && !whole.is_empty());
    }
}
