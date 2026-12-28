//! The creature type words of a text that read as others ([`super::Words`]).

use crate::characteristics::{Subtype, Types};

/// How many creature type words of one text can read as another at once.
const MOST: usize = 4;

/// How many bits number a creature type among them all ([`CREATURE_TYPES`]).
const BITS: usize = 9;

/// How many creature types there are ([CR 205.3m]).
///
/// [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
const COUNT: usize = {
    let (mut i, mut count) = (0, 0);
    while i < Subtype::ALL.len() {
        count += is_creature_type(i) as usize;
        i += 1;
    }
    count
};

const _: () = assert!(COUNT <= 1 << BITS && 2 * BITS * MOST <= 72);

/// Whether the subtype at `i` in [`Subtype::ALL`] is a creature type.
const fn is_creature_type(i: usize) -> bool {
    Subtype::ALL[i].card_type().0 & Types::CREATURE.0 != 0
}

/// The creature types, in [`Subtype`]'s order.
static CREATURE_TYPES: [Subtype; COUNT] = {
    let mut types = [Subtype::ALL[0]; COUNT];
    let (mut i, mut n) = (0, 0);
    while i < Subtype::ALL.len() {
        if is_creature_type(i) {
            types[n] = Subtype::ALL[i];
            n += 1;
        }
        i += 1;
    }
    types
};

/// For each creature type word that reads as another, its place in [`CREATURE_TYPES`] and that of
/// what it reads as, nine bits each, in the words' order: two texts with the same changes are then
/// equal whatever order those were made in. A place with no such word names the first type twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct CreatureTypeWords([u8; 9]);

impl CreatureTypeWords {
    /// Each word reads as itself.
    pub(super) const NONE: Self = Self([0; 9]);

    /// The changes in force.
    fn changed(&self) -> impl Iterator<Item = (Subtype, Subtype)> {
        let mut bytes = [0; 16];
        bytes[..9].copy_from_slice(&self.0);
        let packed = u128::from_le_bytes(bytes);
        let place = move |at: usize| (packed >> (BITS * at)) as usize & ((1 << BITS) - 1);
        (0..MOST)
            .map(move |n| (place(2 * n), place(2 * n + 1)))
            .take_while(|(word, reads)| word != reads)
            .map(|(word, reads)| (CREATURE_TYPES[word], CREATURE_TYPES[reads]))
    }

    /// What `word` reads as.
    pub(super) fn read(&self, word: Subtype) -> Subtype {
        (self.changed().find(|&(printed, _)| printed == word)).map_or(word, |(_, reads)| reads)
    }

    /// Whether every word that reads as `from` can be made to read as another.
    pub(super) fn has_room_for(&self, from: Subtype) -> bool {
        self.changed().count() < MOST || self.changed().any(|(printed, _)| printed == from)
    }

    /// Makes every word that reads as `from` read as `to`. Nothing without room for it
    /// ([`CreatureTypeWords::has_room_for`]).
    pub(super) fn change(&mut self, from: Subtype, to: Subtype) {
        if !self.has_room_for(from) {
            debug_assert!(false, "no room for another creature type word");
            return;
        }
        let own = (!self.changed().any(|(printed, _)| printed == from)).then_some((from, from));
        let mut pairs: Vec<_> = (self.changed().chain(own))
            .map(|(printed, reads)| (printed, if reads == from { to } else { reads }))
            .filter(|(printed, reads)| printed != reads)
            .collect();
        pairs.sort_by_key(|(printed, _)| printed.index());
        let place = |subtype: Subtype| {
            (CREATURE_TYPES.binary_search_by_key(&subtype.index(), |s| s.index()))
                .expect("a creature type")
        };
        let packed = (pairs.iter())
            .flat_map(|&(printed, reads)| [place(printed), place(reads)])
            .enumerate()
            .fold(0u128, |packed, (at, n)| packed | (n as u128) << (BITS * at));
        self.0.copy_from_slice(&packed.to_le_bytes()[..9]);
    }
}

#[cfg(test)]
mod tests {
    use crate::characteristics::{Subtype, Subtypes, Types};
    use crate::words::{SubtypeWord, SubtypeWords, TextChange, Words};

    fn changing(words: Words, from: Subtype, to: Subtype) -> Words {
        words.changing(TextChange::of_subtypes(from, to))
    }

    /// Four words can read as others at once, whatever types they are.
    #[test]
    fn four_changes_are_kept() {
        let types: Vec<_> = Subtypes::every(Types::CREATURE).iter().collect();
        let [.., last] = types[..] else {
            panic!("no creature types")
        };
        for four in types[..types.len() - 1].as_chunks::<4>().0 {
            let words = four.iter().rev().fold(Words::NONE, |words, &from| {
                assert!(words.has_room_for(TextChange::of_subtypes(from, last)));
                changing(words, from, last)
            });
            for &word in four {
                assert_eq!(SubtypeWord::new(word).read(&words), last);
            }
            assert!(!words.has_room_for(TextChange::of_subtypes(last, four[0])));
            assert!(words.has_room_for(TextChange::of_subtypes(four[0], last)));
        }
    }

    /// CR 612.1: the change reaches the type line and each subtype word, and changes compose in
    /// the order they were made.
    #[test]
    fn a_creature_type_reads_as_another() {
        let words = changing(Words::NONE, Subtype::Goblin, Subtype::Elf);
        let read = |words: &Words, word| SubtypeWord::new(word).read(words);
        assert_eq!(read(&words, Subtype::Goblin), Subtype::Elf);
        assert_eq!(read(&words, Subtype::Elf), Subtype::Elf);
        assert_eq!(read(&words, Subtype::Forest), Subtype::Forest);
        let line = SubtypeWords::new(Subtypes::of(&[Subtype::Goblin, Subtype::Warrior]));
        assert_eq!(
            line.read(&words),
            Subtypes::of(&[Subtype::Elf, Subtype::Warrior])
        );
        let words = changing(words, Subtype::Elf, Subtype::Zombie);
        assert_eq!(read(&words, Subtype::Goblin), Subtype::Zombie);
        assert_eq!(read(&words, Subtype::Elf), Subtype::Zombie);
        assert!(!words.is_none());
    }

    /// "Goblin" changed to "Elf" and back is "Goblin" again, and "Elf" went with it.
    #[test]
    fn a_change_back_reads_as_printed() {
        let words = changing(Words::NONE, Subtype::Goblin, Subtype::Elf);
        let words = changing(words, Subtype::Elf, Subtype::Goblin);
        assert_eq!(SubtypeWord::new(Subtype::Elf).read(&words), Subtype::Goblin);
        assert_eq!(
            SubtypeWord::new(Subtype::Goblin).read(&words),
            Subtype::Goblin
        );
        assert!(words.changes_subtypes());
    }

    /// CR 702.73a: "Changeling" names no creature type, so a changeling stays every one.
    #[test]
    fn a_changeling_keeps_every_type() {
        let words = changing(Words::NONE, Subtype::Goblin, Subtype::Elf);
        let every = Subtypes::every(Types::CREATURE);
        assert_eq!(SubtypeWords::new(every).read(&words), every);
    }
}
