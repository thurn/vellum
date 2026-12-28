//! Searches of the cards that are remembered from one card's scenarios to the next.
//!
//! The generator often needs some card that a filter accepts. Thousands of cards ask with the
//! same filters, such as "target creature", and a filter that few cards or none meet makes a
//! search read them all. Each search used to start again from the first card, several times for
//! each card that scenarios are generated for, so the time to generate every card's scenarios
//! grew with the square of the number of cards. A search here is kept, and goes on from the card
//! where the last one that asked the same stopped.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, PoisonError};

use vellum_card::CardDef;

/// Values that are made once, each under a `K` that says all that decides it. They are found by a
/// hash of their keys, which not every part of a key could be ordered by. The hasher has fixed
/// keys, so no run differs from another. Keys with one hash share a list.
pub(super) struct Kept<K, V>(Mutex<BTreeMap<u64, Alike<K, V>>>);

/// The values whose keys have one hash.
type Alike<K, V> = Vec<(K, Arc<V>)>;

impl<K: Eq + Hash, V> Kept<K, V> {
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    /// The value under `key`, which `make` makes the first time. The lock is held only to find
    /// the value, so that threads with other values do not wait.
    pub fn get(&self, key: K, make: impl FnOnce() -> V) -> Arc<V> {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let hash = hasher.finish();
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let alike = kept.entry(hash).or_default();
        if let Some((_, value)) = alike.iter().find(|(known, _)| *known == key) {
            return Arc::clone(value);
        }
        let value = Arc::new(make());
        alike.push((key, Arc::clone(&value)));
        value
    }
}

/// Kept searches, each under a `K` that says all that decides what it finds. Meant for a
/// `static`: the cards do not change while the program runs.
pub(super) struct Searches<K, T>(Kept<K, Mutex<Search<T>>>);

/// One search: what it has found so far, in the order of the cards, and the index of the first
/// card it has not read.
struct Search<T> {
    found: Vec<T>,
    next: usize,
}

impl<K: Eq + Hash, T: Copy> Searches<K, T> {
    pub const fn new() -> Self {
        Self(Kept::new())
    }

    /// What `accepts` makes of the first of `cards` for which it is something that `allowed`
    /// allows. Every call with the same `key` must pass the same `cards` and an `accepts` that
    /// gives the same answers. What only this call wants, such as a card other than its own,
    /// belongs in `allowed`.
    pub fn first(
        &self,
        key: K,
        cards: &[&'static CardDef],
        accepts: impl Fn(&'static CardDef) -> Option<T>,
        allowed: impl Fn(&T) -> bool,
    ) -> Option<T> {
        let search = self.0.get(key, || {
            Mutex::new(Search {
                found: Vec::new(),
                next: 0,
            })
        });
        let mut search = search.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(&known) = search.found.iter().find(|found| allowed(found)) {
            return Some(known);
        }
        while let Some(card) = cards.get(search.next) {
            let accepted = accepts(card);
            search.next += 1;
            if let Some(found) = accepted {
                search.found.push(found);
                if allowed(&found) {
                    return Some(found);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use vellum_card::Types;

    /// Asking again, with other cards refused each time, gives what a search from the first
    /// card would give, and reads no card twice.
    #[test]
    fn a_kept_search_finds_what_a_fresh_one_does() {
        let cards = crate::CARDS.cards();
        let searches = Searches::<Types, &'static str>::new();
        let read = Cell::new(0);
        for types in [Types::ARTIFACT, Types::DUNGEON.union(Types::LAND)] {
            read.set(0);
            let mut refused: Vec<&str> = Vec::new();
            for step in 0..5 {
                let accepts = |card: &'static CardDef| {
                    card.front().types.contains(types).then_some(card.name)
                };
                let fresh = cards
                    .iter()
                    .filter_map(|card| accepts(card))
                    .find(|name| !refused.contains(name));
                let counted = |card| {
                    read.set(read.get() + 1);
                    accepts(card)
                };
                let kept = searches.first(types, cards, counted, |name| !refused.contains(name));
                assert_eq!(kept, fresh, "without {refused:?}");
                // The fourth search refuses nothing, after three that refused what was found.
                if step == 2 {
                    refused.clear();
                } else {
                    refused.extend(fresh);
                }
            }
            assert!(read.get() <= cards.len(), "a card was read twice");
        }
    }
}
