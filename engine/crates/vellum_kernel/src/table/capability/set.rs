//! [`Capabilities`]: a fixed-size set of [`Capability`].
//!
//! Implements: none. Holds which game mechanics the current card pool can use.

use super::Capability;

const WORDS: u32 = 7;

/// A set of [`Capability`], one bit each, in seven 64-bit words. A capability's word index is a
/// constant wherever it is named, so testing one ([`Capabilities::contains`]) reads one word
/// and is one AND.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Capabilities([u64; WORDS as usize]);

impl Capabilities {
    /// The set of no capability.
    pub const NONE: Capabilities = Capabilities([0; WORDS as usize]);

    /// How many capabilities a set can hold.
    pub const BITS: u32 = WORDS * u64::BITS;

    /// The set of `capability` alone.
    #[inline]
    #[must_use]
    pub const fn of(capability: Capability) -> Capabilities {
        let (word, mask) = capability.word_and_mask();
        let mut words = [0; WORDS as usize];
        words[word] = mask;
        Capabilities(words)
    }

    /// The set of each of `capabilities`, for a constant that [`crate::table::GameTable::can_any`]
    /// tests.
    #[must_use]
    pub const fn any_of<const N: usize>(capabilities: [Capability; N]) -> Capabilities {
        let mut set = Capabilities::NONE;
        let mut index = 0;
        while index < N {
            set = set.union(Capabilities::of(capabilities[index]));
            index += 1;
        }
        set
    }

    /// The capabilities in either set.
    #[inline]
    #[must_use]
    pub const fn union(self, other: Capabilities) -> Capabilities {
        Capabilities([
            self.0[0] | other.0[0],
            self.0[1] | other.0[1],
            self.0[2] | other.0[2],
            self.0[3] | other.0[3],
            self.0[4] | other.0[4],
            self.0[5] | other.0[5],
            self.0[6] | other.0[6],
        ])
    }

    /// Whether the set has `capability`.
    #[inline]
    #[must_use]
    pub const fn contains(self, capability: Capability) -> bool {
        let (word, mask) = capability.word_and_mask();
        self.0[word] & mask != 0
    }

    /// Whether the two sets share a capability.
    #[inline]
    #[must_use]
    pub const fn intersects(self, other: Capabilities) -> bool {
        (self.0[0] & other.0[0])
            | (self.0[1] & other.0[1])
            | (self.0[2] & other.0[2])
            | (self.0[3] & other.0[3])
            | (self.0[4] & other.0[4])
            | (self.0[5] & other.0[5])
            | (self.0[6] & other.0[6])
            != 0
    }

    /// Whether the set has every capability of `other`.
    #[inline]
    #[must_use]
    pub const fn contains_all(self, other: Capabilities) -> bool {
        self.0[0] & other.0[0] == other.0[0]
            && self.0[1] & other.0[1] == other.0[1]
            && self.0[2] & other.0[2] == other.0[2]
            && self.0[3] & other.0[3] == other.0[3]
            && self.0[4] & other.0[4] == other.0[4]
            && self.0[5] & other.0[5] == other.0[5]
            && self.0[6] & other.0[6] == other.0[6]
    }

    /// The set of `capability` if `yes`, else the empty set.
    #[inline]
    #[must_use]
    pub const fn when(yes: bool, capability: Capability) -> Capabilities {
        if yes {
            Self::of(capability)
        } else {
            Self::NONE
        }
    }
}

impl core::ops::BitOr for Capabilities {
    type Output = Capabilities;

    #[inline]
    fn bitor(self, other: Capabilities) -> Capabilities {
        self.union(other)
    }
}

impl core::ops::BitOrAssign for Capabilities {
    #[inline]
    fn bitor_assign(&mut self, other: Capabilities) {
        *self = self.union(other);
    }
}

impl Capability {
    /// The index of the word that holds this capability's bit, and the bit's mask in it.
    #[inline]
    const fn word_and_mask(self) -> (usize, u64) {
        let n = self as u32;
        ((n / u64::BITS) as usize, 1 << (n % u64::BITS))
    }

    /// The set of this capability alone.
    #[inline]
    pub(in crate::table) const fn bit(self) -> Capabilities {
        Capabilities::of(self)
    }
}

impl crate::table::GameTable {
    /// Whether a card of the game has any of `capabilities`, in one AND for each word that names
    /// one. Name the set in a constant, with [`Capabilities::any_of`]: built where it is tested,
    /// a set of several was a loop the compiler called out of line.
    #[inline]
    pub fn can_any(&self, capabilities: Capabilities) -> bool {
        self.capabilities.intersects(capabilities)
    }
}

/// What a filter that names the cards spliced onto a spell needs
/// ([`vellum_card::Filter::SameNameAsSplicedOnto`]).
pub(super) const SPLICED_NAMES: Capabilities =
    Capabilities::any_of([Capability::SameName, Capability::ReadsSplicedCards]);

/// What a static ability needs whose effect the layers keep as an entry of the Effects store.
pub(super) fn kept_by_layers(modification: &vellum_card::Modification) -> Capabilities {
    use vellum_card::Modification;
    let copies = matches!(modification, Modification::CopyEntryChoice);
    let takes_text = matches!(modification, Modification::FullTextOfGraveyardTop { .. });
    let changes_words = matches!(modification, Modification::ReadColorWordsAsChosen);
    // The refresh of the layers asks for the kept effects by one test, which this answers too.
    Capabilities::when(copies || takes_text, Capability::CopiesEntryChoice)
        | Capabilities::when(takes_text, Capability::TakesFullText)
        | Capabilities::when(takes_text, Capability::LayerInputs)
        | Capabilities::when(changes_words, Capability::ChangesWordsOfAll)
}

#[cfg(test)]
mod tests {
    use super::{Capabilities, Capability};

    #[test]
    fn a_capability_in_the_second_word_is_set_and_read_alone() {
        let late = Capability::EmblemStatics;
        assert!(late as u32 >= u64::BITS);
        let set = Capabilities::of(late);
        assert!(set.contains(late));
        assert!(!set.contains(Capability::EnteredThisTurn));
        assert!(!Capabilities::of(Capability::EnteredThisTurn).contains(late));
        let both = set | Capabilities::of(Capability::DefinesColor);
        assert!(both.contains(late) && both.contains(Capability::DefinesColor));
        assert!(both.intersects(set) && both.contains_all(set) && !set.contains_all(both));
        assert!(!Capabilities::NONE.intersects(both));
    }

    #[test]
    fn a_capability_in_the_third_word_is_set_and_read_alone() {
        let second = Capability::Devotion;
        let third = Capabilities::of(Capability::ForbidKeywords);
        assert_eq!(third, Capabilities([0, 0, 1 << 1, 0, 0, 0, 0]));
        let both = Capabilities::of(second) | third;
        assert!(both.contains(second) && !third.contains(second));
        assert!(both.contains(Capability::ForbidKeywords));
        assert!(both.intersects(third) && both.contains_all(third));
        assert!(!third.contains_all(both) && !third.intersects(Capabilities::of(second)));
        let other = Capabilities::of(Capability::XTargets);
        assert!(!third.intersects(other));
        assert!(third.intersects(other | third));
    }

    #[test]
    fn a_capability_in_the_fourth_word_is_set_and_read_alone() {
        let fourth = Capabilities::of(Capability::ReadsDamagedBy);
        assert_eq!(fourth, Capabilities([0, 0, 0, 1, 0, 0, 0]));
        let both = Capabilities::of(Capability::ForbidKeywords) | fourth;
        assert!(both.contains(Capability::ReadsDamagedBy));
        assert!(both.intersects(fourth) && both.contains_all(fourth));
        assert!(!fourth.contains_all(both));
        assert!(!fourth.contains(Capability::ForbidKeywords));
    }

    #[test]
    fn a_capability_in_the_fifth_word_is_set_and_read_alone() {
        let fifth = Capabilities::of(Capability::CopiesEntryChoice);
        assert_eq!(fifth, Capabilities([0, 0, 0, 0, 1, 0, 0]));
        let both = Capabilities::of(Capability::ReadsDamagedBy) | fifth;
        assert!(both.contains(Capability::CopiesEntryChoice));
        assert!(both.intersects(fifth) && both.contains_all(fifth));
        assert!(!fifth.contains_all(both));
        assert!(!fifth.contains(Capability::ReadsDamagedBy));
    }

    #[test]
    fn a_capability_in_the_sixth_word_is_set_and_read_alone() {
        let sixth = Capabilities::of(Capability::WatchesStack);
        assert_eq!(sixth, Capabilities([0, 0, 0, 0, 0, 1, 0]));
        let both = Capabilities::of(Capability::CopiesEntryChoice) | sixth;
        assert!(both.contains(Capability::WatchesStack));
        assert!(both.intersects(sixth) && both.contains_all(sixth));
        assert!(!sixth.contains_all(both));
        assert!(!sixth.contains(Capability::CopiesEntryChoice));
    }

    #[test]
    fn a_capability_in_the_seventh_word_is_set_and_read_alone() {
        let early = Capability::EnteredThisTurn;
        let late = Capability::TestSeventhWord;
        let first = Capabilities::of(early);
        let seventh = Capabilities::of(late);
        let both = Capabilities::any_of([early, late]);
        assert!(seventh.contains(late) && !seventh.contains(early));
        assert!(both.contains(late) && both.contains(early));
        assert!(both.intersects(seventh) && both.contains_all(seventh));
        assert!(!first.intersects(seventh) && !first.contains_all(seventh));
    }
}
