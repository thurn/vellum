//! The marks on the entries of a paused run's record of answers ([`super::Resolving`]).
//!
//! Implements: none. Holds bit sets that index a record of answers.

use std::fmt::Debug;
use std::hash::{Hash, Hasher};

use crate::fixed::Full;

/// A set of a record's entries, by position: which hold a random outcome, a slot or a secret.
///
/// It marks every position the layout's record can have: the 32 of a
/// [`Small`](crate::layout::Small) one in a `u32`, and any of a
/// [`Large`](crate::layout::Large) one, which grows, in a list of words. Two masks with the same
/// marks are equal, since a list ends with a word that has a mark.
pub trait EntryMask: Clone + Debug + Default + Eq + Send + Sync {
    /// The marks, with entry `i` in bit `i % 32` of word `i / 32`.
    fn words(&self) -> &[u32];

    /// The mask with the marks of `words`, which the layout's record must have the positions for.
    fn from_words(words: &[u32]) -> Self;

    /// Marks the entry at `position`, or refuses one that no record of the layout reaches.
    fn insert(&mut self, position: usize) -> Result<(), Full>;

    /// Marks every entry that `other` marks too.
    fn merge(&mut self, other: &Self);

    /// Whether the entry at `position` is marked.
    #[inline]
    fn contains(&self, position: usize) -> bool {
        (self.words().get(position / WORD)).is_some_and(|word| word >> (position % WORD) & 1 != 0)
    }

    /// Feeds the marks to `h`. A mask with no mark past the first 32 entries hashes as one `u32` in
    /// either layout, and so as it did when a [`Large`](crate::layout::Large) one could hold no more:
    /// a position keeps its hash ([`crate::State::canonical_hash`]), which the benchmark corpora pin.
    /// A mask is not `Hash` itself, since a list of words would feed its length too.
    fn hash_marks<H: Hasher>(&self, h: &mut H) {
        match self.words() {
            [] => 0u32.hash(h),
            words => words.iter().for_each(|word| word.hash(h)),
        }
    }

    /// Whether no entry is marked.
    #[inline]
    fn is_empty(&self) -> bool {
        self.words().iter().all(|&word| word == 0)
    }
}

const WORD: usize = u32::BITS as usize;

impl EntryMask for u32 {
    #[inline]
    fn words(&self) -> &[u32] {
        std::slice::from_ref(self)
    }

    fn from_words(words: &[u32]) -> Self {
        debug_assert!(words.len() <= 1, "the record fits the layout");
        words.first().copied().unwrap_or(0)
    }

    #[inline]
    fn insert(&mut self, position: usize) -> Result<(), Full> {
        if position >= WORD {
            return Err(Full::here());
        }
        *self |= 1 << position;
        Ok(())
    }

    #[inline]
    fn merge(&mut self, other: &Self) {
        *self |= other;
    }
}

impl EntryMask for Vec<u32> {
    fn words(&self) -> &[u32] {
        self
    }

    fn from_words(words: &[u32]) -> Self {
        let end = words.iter().rposition(|&word| word != 0);
        words[..end.map_or(0, |last| last + 1)].to_vec()
    }

    fn insert(&mut self, position: usize) -> Result<(), Full> {
        let word = position / WORD;
        if word >= self.len() {
            self.resize(word + 1, 0);
        }
        self[word] |= 1 << (position % WORD);
        Ok(())
    }

    fn merge(&mut self, other: &Self) {
        if other.len() > self.len() {
            self.resize(other.len(), 0);
        }
        for (word, more) in self.iter_mut().zip(other) {
            *word |= more;
        }
    }
}
