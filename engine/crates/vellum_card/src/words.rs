//! Words: the color words and subtypes a card's text names, which a text-changing effect can
//! change ([CR 612.1]): "Some continuous effects change an object’s text. This can apply to
//! any words or symbols printed on that object, but generally affects only that object’s
//! rules text (which appears in its text box) and/or the text that appears in its type line."
//!
//! A word is a value of a type with a private field, and the only way to its value is
//! `read`, which takes the [`Words`] of the object whose text names it.
//!
//! Only words used as what they are change ([CR 612.2]): "A text-changing effect changes
//! only those words that are used in the correct way (for example, a Magic color word being
//! used as a color word, a land type word used as a land type, or a creature type word used
//! as a creature type)." So a card's name is a plain string, and a mana symbol is a
//! [`crate::ManaColor`], never a word.
//!
//! [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
//! [CR 612.2]: https://yawgatog.com/resources/magic-rules/#R6122

use crate::characteristics::{BasicLandTypes, Colors, Keywords, Subtype, Subtypes, Types};

mod change;
mod creature_types;
use change::Replaced;
pub use change::TextChange;
use creature_types::CreatureTypeWords;

/// The text changes on one object: for each color word, basic land type word and creature type
/// word, the word it reads as instead. Several text-changing effects compose into one `Words`, each
/// applied to what the earlier ones left.
///
/// Thirteen bytes, which is what a continuous effect that keeps one has room for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Words {
    /// What each color word reads as: for each color in [`Colors::EACH`]'s order, three bits naming
    /// the color ([`AS_PRINTED`]).
    colors: [u8; 2],
    /// What each basic land type word reads as, likewise, in [`BasicLandTypes::SUBTYPES`]' order,
    /// and [`CREATURE_TYPES_CHANGED`].
    subtypes: [u8; 2],
    /// What each creature type word that reads as another reads as.
    creature_types: CreatureTypeWords,
}

const _: () = assert!(size_of::<Words>() == 13);

/// The bit of [`Words::subtypes`] that says that some creature type word reads as another, so that
/// one test tells the many readers of a game without a text change that no subtype word does.
const CREATURE_TYPES_CHANGED: u16 = 1 << 15;

/// Five packed words that each read as themselves: three bits a word.
const AS_PRINTED: u16 = 0b100_011_010_001_000;

/// The place that word `i` of the packed colors or basic land types reads as.
fn reads_as(packed: u16, i: usize) -> usize {
    usize::from((packed >> (3 * i)) & 0b111)
}

/// `packed` with every word that read as the one at `from` reading as the one at `to`.
fn replacing(packed: u16, from: usize, to: usize) -> u16 {
    (0..5).fold(packed, |packed, i| {
        if reads_as(packed, i) == from {
            let to = u16::try_from(to).unwrap_or(0);
            packed & !(0b111 << (3 * i)) | to << (3 * i)
        } else {
            packed
        }
    })
}

/// No changes: the filler of a fixed-capacity list's unused places.
impl Default for Words {
    fn default() -> Self {
        Words::NONE
    }
}

impl Words {
    /// No changes: each word reads as itself.
    pub const NONE: Words = Words {
        colors: AS_PRINTED.to_le_bytes(),
        subtypes: AS_PRINTED.to_le_bytes(),
        creature_types: CreatureTypeWords::NONE,
    };

    /// These changes, then every instance of the color word `from` replaced with `to`: a
    /// word that read as `from` reads as `to`. Each is one color.
    #[must_use]
    pub fn changing_color(mut self, from: Colors, to: Colors) -> Words {
        debug_assert!(from.0.is_power_of_two() && to.0.is_power_of_two());
        let place = |color: Colors| color.0.trailing_zeros() as usize;
        let colors = u16::from_le_bytes(self.colors);
        self.colors = replacing(colors, place(from), place(to)).to_le_bytes();
        self
    }

    /// These changes, then every instance of the basic land type word `from` replaced with
    /// `to`.
    fn changing_land_type(mut self, from: BasicLandWord, to: BasicLandWord) -> Words {
        let subtypes = u16::from_le_bytes(self.subtypes);
        self.subtypes = replacing(subtypes, usize::from(from.0), usize::from(to.0)).to_le_bytes();
        self
    }

    /// These changes, then every instance of the creature type word `from` replaced with `to`.
    fn changing_creature_type(mut self, from: Subtype, to: Subtype) -> Words {
        self.creature_types.change(from, to);
        let mut subtypes = u16::from_le_bytes(self.subtypes) & !CREATURE_TYPES_CHANGED;
        if self.creature_types != CreatureTypeWords::NONE {
            subtypes |= CREATURE_TYPES_CHANGED;
        }
        self.subtypes = subtypes.to_le_bytes();
        self
    }

    /// Whether `change` can be applied to these: a text keeps the changes of a few creature type
    /// words, as many as the four copies of a card a deck may have can make.
    pub fn has_room_for(&self, change: TextChange) -> bool {
        match change.replaced() {
            Replaced::Color(..) | Replaced::LandType(..) | Replaced::EveryColor(_) => true,
            Replaced::CreatureType(from, _) => self.creature_types.has_room_for(from),
        }
    }

    /// The colors that `printed`, colors a text names in words, read as: "devotion to white". Colors
    /// that a player chose or that an object has are no words, and never go through this.
    #[inline]
    #[must_use]
    pub fn colors_of(&self, printed: Colors) -> Colors {
        ColorWords::new(printed).read(self)
    }

    /// What one color reads as.
    fn color(&self, color: Colors) -> Colors {
        let colors = u16::from_le_bytes(self.colors);
        let mut read = Colors::NONE;
        for (i, &each) in Colors::EACH.iter().enumerate() {
            if color.contains(each) {
                read = read.union(Colors::EACH[reads_as(colors, i)]);
            }
        }
        read
    }

    /// What one subtype reads as. Out of line: only an object whose text changed a subtype
    /// word asks ([`Words::changes_subtypes`]), and inlined into a reader such as a filter's
    /// test it made every call of that reader save more registers.
    #[cold]
    #[inline(never)]
    fn subtype(&self, subtype: Subtype) -> Subtype {
        BasicLandWord::of_subtype(subtype).map_or_else(
            || self.creature_types.read(subtype),
            |word| {
                let place = reads_as(u16::from_le_bytes(self.subtypes), usize::from(word.0));
                BasicLandWord::EACH[place].subtype()
            },
        )
    }
}

impl Words {
    /// These changes, then `change`.
    #[must_use]
    pub fn changing(self, change: TextChange) -> Words {
        match change.replaced() {
            Replaced::Color(from, to) => self.changing_color(from, to),
            Replaced::LandType(from, to) => self.changing_land_type(from, to),
            Replaced::CreatureType(from, to) => self.changing_creature_type(from, to),
            Replaced::EveryColor(to) => {
                (Colors::EACH.into_iter()).fold(self, |words, from| words.changing_color(from, to))
            }
        }
    }

    /// Whether every word reads as printed.
    #[inline]
    pub fn is_none(&self) -> bool {
        !self.changes_subtypes() && self.colors == Words::NONE.colors
    }

    /// Whether some subtype word reads as another: the type line, a land type or a landwalk
    /// may read otherwise than printed.
    #[inline]
    pub fn changes_subtypes(&self) -> bool {
        self.subtypes != Words::NONE.subtypes
    }

    /// The landwalk keywords among `keywords` as these words read them: "forestwalk" whose
    /// "Forest" reads as "Island" is islandwalk ([CR 702.14a]): "Landwalk is a generic term
    /// that appears within an object's rules text as “[type]walk,” where [type] is usually a
    /// land type". The other keywords are kept.
    ///
    /// [CR 702.14a]: https://yawgatog.com/resources/magic-rules/#R70214a
    #[inline]
    #[must_use]
    pub fn landwalk(&self, keywords: Keywords) -> Keywords {
        if !self.changes_subtypes() || !keywords.intersects(Keywords::ANY_LANDWALK) {
            return keywords;
        }
        self.landwalk_changed(keywords)
    }

    /// [`Words::landwalk`] when some subtype word reads otherwise and `keywords` has a
    /// landwalk.
    #[cold]
    #[inline(never)]
    fn landwalk_changed(&self, keywords: Keywords) -> Keywords {
        let mut read = keywords.minus(Keywords::ANY_LANDWALK);
        for (walk, land) in Keywords::LANDWALK {
            if keywords.contains(walk) {
                let reads = self.subtype(land);
                if let Some(&(other, _)) = Keywords::LANDWALK.iter().find(|&&(_, s)| s == reads) {
                    read = read.union(other);
                }
            }
        }
        read
    }
}

/// One word from [`BasicLandTypes::SUBTYPES`], stored as its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BasicLandWord(u8);

impl BasicLandWord {
    const EACH: [Self; 5] = [Self(0), Self(1), Self(2), Self(3), Self(4)];

    /// The word for `subtype`, if it names a basic land type.
    pub fn of_subtype(subtype: Subtype) -> Option<Self> {
        BasicLandTypes::SUBTYPES
            .iter()
            .zip(Self::EACH)
            .find_map(|(&(_, land), word)| (land == subtype).then_some(word))
    }

    /// The subtype this word names as printed.
    fn subtype(self) -> Subtype {
        BasicLandTypes::SUBTYPES[usize::from(self.0)].1
    }
}

/// A word a player may choose to replace, or to replace it with, as a text-changing effect
/// that names color words and basic land types begins: "replacing all instances of one color
/// word with another or one basic land type with another". Numbered for a catalog prompt:
/// the five colors in [`Colors::EACH`]'s order, then the five basic land types in
/// [`BasicLandTypes::SUBTYPES`]' order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextWord {
    Color(Colors),
    LandType(Subtype),
}

impl TextWord {
    /// How many there are.
    pub const COUNT: u8 = 10;

    /// The word numbered `n`.
    pub const fn of_number(n: u8) -> Option<TextWord> {
        let i = n as usize;
        if i < 5 {
            Some(TextWord::Color(Colors::EACH[i]))
        } else if i < 10 {
            Some(TextWord::LandType(BasicLandTypes::SUBTYPES[i - 5].1))
        } else {
            None
        }
    }

    /// Its number. A subtype outside the five basic land types returns [`TextWord::COUNT`].
    pub const fn number(self) -> u8 {
        match self {
            // The number of trailing zeros in a byte is at most eight.
            TextWord::Color(color) => color.0.trailing_zeros().to_le_bytes()[0],
            TextWord::LandType(subtype) => {
                let mut i = 0u8;
                while i < 5 {
                    if BasicLandTypes::SUBTYPES[i as usize].1.index() == subtype.index() {
                        return 5 + i;
                    }
                    i += 1;
                }
                TextWord::COUNT
            }
        }
    }

    /// What it is called: "Red", "Forest".
    pub fn name(self) -> &'static str {
        match self {
            TextWord::Color(color) => (Colors::EACH.iter().zip(Colors::NAMES))
                .find_map(|(&c, name)| (c == color).then_some(name))
                .unwrap_or("No color"),
            TextWord::LandType(subtype) => subtype.name(),
        }
    }

    /// The change that replaces this word with `to`, if both are words of one kind and they
    /// differ: one color word can only be replaced with another color word, and a word with
    /// a different word (Mind Bend's ruling: "It can't change a word to the same word.").
    pub fn to(self, to: TextWord) -> Option<TextChange> {
        match (self, to) {
            (TextWord::Color(from), TextWord::Color(to)) if from != to => {
                Some(TextChange::of_colors(from, to))
            }
            (TextWord::LandType(from), TextWord::LandType(to)) if from != to => {
                BasicLandWord::of_subtype(from)?;
                BasicLandWord::of_subtype(to)?;
                Some(TextChange::of_subtypes(from, to))
            }
            (
                TextWord::Color(_) | TextWord::LandType(_),
                TextWord::Color(_) | TextWord::LandType(_),
            ) => None,
        }
    }
}

/// Which words a text-changing effect may replace ([CR 612.2]): "A text-changing effect
/// changes only those words that are used in the correct way". Mind Bend names color words
/// and basic land types, Magical Hack only basic land types, Sleight of Mind only color words,
/// and Artificial Evolution only creature types. Its controller chooses the word to replace among these, and the new word is
/// another of the same kind ([`TextWord::to`]).
///
/// [CR 612.2]: https://yawgatog.com/resources/magic-rules/#R6122
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextWords {
    /// "one color word with another or one basic land type with another".
    ColorsAndLandTypes,
    /// "one color word with another".
    Colors,
    /// "one basic land type with another".
    LandTypes,
    /// "one creature type with another", where the new one can't be Wall. These are no
    /// [`TextWord`]s: they are chosen as any creature type is
    /// ([`crate::ChosenKind::CreatureType`]).
    CreatureTypesButWall,
    /// "one creature type with [this one]": only the type to replace is chosen, as
    /// [`TextWords::CreatureTypesButWall`] asks for it. The new type is a word of the text that makes
    /// the change, which another text change may itself have changed. New Blood.
    CreatureTypesTo(SubtypeWord),
}

impl TextWords {
    /// Whether `word` is one of these.
    pub const fn contains(self, word: TextWord) -> bool {
        match (self, word) {
            (TextWords::ColorsAndLandTypes, _)
            | (TextWords::Colors, TextWord::Color(_))
            | (TextWords::LandTypes, TextWord::LandType(_)) => true,
            (TextWords::Colors, TextWord::LandType(_))
            | (TextWords::LandTypes, TextWord::Color(_))
            | (TextWords::CreatureTypesButWall | TextWords::CreatureTypesTo(_), _) => false,
        }
    }

    /// Whether these include the basic land types, so that a text change can make a word
    /// read as any of the five.
    pub const fn land_types(self) -> bool {
        matches!(self, TextWords::ColorsAndLandTypes | TextWords::LandTypes)
    }

    /// How a card whose text has the changes `words` says them: "one color word with another or one
    /// basic land type with another".
    pub fn phrase(self, words: &Words) -> String {
        match self {
            TextWords::CreatureTypesTo(to) => {
                return format!("one creature type with {}", to.read(words).name());
            }
            TextWords::ColorsAndLandTypes => {
                "one color word with another or one basic land type with another"
            }
            TextWords::Colors => "one color word with another",
            TextWords::LandTypes => "one basic land type with another",
            TextWords::CreatureTypesButWall => {
                "one creature type with another. The new creature type can't be Wall"
            }
        }
        .to_owned()
    }
}

/// Color words: "red", "white and blue". Holds a set, since a card names several at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColorWords {
    colors: Colors,
    /// Whether the card prints a word for them, which a text change can then replace
    /// ([CR 612.1](https://yawgatog.com/resources/magic-rules/#R6121)).
    printed: bool,
}

impl ColorWords {
    /// The words for `colors`, as a card's text prints them.
    #[inline]
    pub const fn new(colors: Colors) -> ColorWords {
        ColorWords {
            colors,
            printed: true,
        }
    }

    /// `colors` that the card's text prints no word for, as "they all share a color" asks about
    /// each color without naming one. No text change alters them.
    #[inline]
    pub const fn unprinted(colors: Colors) -> ColorWords {
        ColorWords {
            colors,
            printed: false,
        }
    }

    /// The colors as printed, before any change to the card's words.
    #[inline]
    #[must_use]
    pub const fn printed(self) -> Colors {
        self.colors
    }

    /// Whether they are the word for one color. A text change gives each word one color, so they
    /// then name one color on any object.
    pub const fn is_one(self) -> bool {
        self.colors.0.is_power_of_two()
    }

    /// The colors these words name on an object with `words`.
    #[inline]
    pub fn read(self, words: &Words) -> Colors {
        if !self.printed || words.colors == Words::NONE.colors {
            self.colors
        } else {
            words.color(self.colors)
        }
    }
}

/// A subtype word: "Aura", "Island", "Elk". The supported text changes replace basic land type
/// words and creature type words. Other subtype words read as printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SubtypeWord(Subtype);

impl SubtypeWord {
    /// The word for `subtype`, as a card's text prints it.
    #[inline]
    pub const fn new(subtype: Subtype) -> SubtypeWord {
        SubtypeWord(subtype)
    }

    /// The subtype as printed, before any change to the card's words.
    #[inline]
    #[must_use]
    pub const fn printed(self) -> Subtype {
        self.0
    }

    /// The part of `words` that changes this word, with every other word as printed: for a text that
    /// names only this one, such as "amass Goblins", whose other words are a rule's.
    #[cold]
    #[inline(never)]
    pub fn alone(self, words: &Words) -> Words {
        let read = self.read(words);
        if read == self.0 {
            Words::NONE
        } else {
            Words::NONE.changing(TextChange::of_subtypes(self.0, read))
        }
    }

    /// The subtype this word names on an object with `words`.
    #[allow(
        clippy::inline_always,
        reason = "the kernel's filters read it in the champion's hottest match"
    )]
    #[inline(always)]
    pub fn read(self, words: &Words) -> Subtype {
        if words.changes_subtypes() {
            words.subtype(self.0)
        } else {
            self.0
        }
    }
}

/// The subtypes a type line prints, which are words of its text too ([CR 612.1], "the text
/// that appears in its type line"): a Forest whose text has "Forest" replaced with "Island"
/// is an Island.
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SubtypeWords(Subtypes);

impl SubtypeWords {
    /// No subtypes.
    pub const NONE: SubtypeWords = SubtypeWords(Subtypes::NONE);

    /// The words for `subtypes`, as a type line prints them.
    #[inline]
    pub const fn new(subtypes: Subtypes) -> SubtypeWords {
        SubtypeWords(subtypes)
    }

    /// The subtypes as printed, with no word read otherwise: what a definition check reads.
    pub(crate) const fn printed(self) -> Subtypes {
        self.0
    }

    /// The subtype words printed on either half of a split card.
    pub(crate) const fn union(self, other: Self) -> Self {
        Self(self.0.union(other.0))
    }

    /// The subtypes these words name on an object with `words`.
    #[inline]
    pub fn read(self, words: &Words) -> Subtypes {
        if words.changes_subtypes() {
            self.read_changed(words)
        } else {
            self.0
        }
    }

    /// Whether these words name `subtype` on an object with `words`. While none of them reads
    /// otherwise, this reads one word of the set and copies none of it.
    #[inline]
    pub fn names(&self, subtype: Subtype, words: &Words) -> bool {
        if words.changes_subtypes() {
            self.read_changed(words).contains(subtype)
        } else {
            self.0.contains(subtype)
        }
    }

    /// [`SubtypeWords::read`] when some subtype word reads otherwise. Out of line, as
    /// [`Words::subtype`] is.
    #[cold]
    #[inline(never)]
    fn read_changed(self, words: &Words) -> Subtypes {
        // A changeling prints no words for the creature types it has (see CR 702.73a), so it
        // keeps them all.
        const EVERY: Subtypes = Subtypes::every(Types::CREATURE);
        if self.0.contains_all(EVERY) {
            return self.0;
        }
        self.0
            .iter()
            .fold(Subtypes::NONE, |set, s| set.with(words.subtype(s)))
    }
}

/// Basic land type words: "is a Mountain", "is a Plains and an Island".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LandTypeWords(BasicLandTypes);

impl LandTypeWords {
    /// The words for `types`, as a card's text prints them.
    #[inline]
    pub const fn new(types: BasicLandTypes) -> LandTypeWords {
        LandTypeWords(types)
    }

    /// The basic land types these words name on an object with `words`.
    #[inline]
    pub fn read(self, words: &Words) -> BasicLandTypes {
        if words.changes_subtypes() {
            self.read_changed(words)
        } else {
            self.0
        }
    }

    /// [`LandTypeWords::read`] when some subtype word reads otherwise. Out of line, as
    /// [`Words::subtype`] is.
    #[cold]
    #[inline(never)]
    fn read_changed(self, words: &Words) -> BasicLandTypes {
        self.0
            .subtypes()
            .filter_map(|s| BasicLandTypes::of_subtype(words.subtype(s)))
            .fold(BasicLandTypes::NONE, BasicLandTypes::union)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BasicLandWord, ColorWords, LandTypeWords, SubtypeWord, SubtypeWords, TextWord, Words,
    };
    use crate::characteristics::{BasicLandTypes, Colors, Keywords, Subtype, Subtypes};

    /// Without changes every word reads as printed.
    #[test]
    fn no_changes_read_as_printed() {
        let words = Words::NONE;
        let both = Colors::WHITE.union(Colors::BLUE);
        assert_eq!(ColorWords::new(both).read(&words), both);
        assert_eq!(SubtypeWord::new(Subtype::Aura).read(&words), Subtype::Aura);
        let line = Subtypes::of(&[Subtype::Human, Subtype::Knight]);
        assert_eq!(SubtypeWords::new(line).read(&words), line);
    }

    /// CR 612.1: a change reaches every instance of the word, in the text and the type line,
    /// and leaves the others.
    #[test]
    fn a_change_replaces_every_instance() {
        let forest = BasicLandWord::of_subtype(Subtype::Forest).unwrap();
        let island = BasicLandWord::of_subtype(Subtype::Island).unwrap();
        let words = Words::NONE
            .changing_color(Colors::RED, Colors::BLUE)
            .changing_land_type(forest, island);
        let red_white = Colors::RED.union(Colors::WHITE);
        assert_eq!(
            ColorWords::new(red_white).read(&words),
            Colors::BLUE.union(Colors::WHITE)
        );
        assert_eq!(
            SubtypeWord::new(Subtype::Forest).read(&words),
            Subtype::Island
        );
        assert_eq!(SubtypeWord::new(Subtype::Aura).read(&words), Subtype::Aura);
        let line = SubtypeWords::new(Subtypes::of(&[Subtype::Forest]));
        assert_eq!(line.read(&words), Subtypes::of(&[Subtype::Island]));
        let types = LandTypeWords::new(BasicLandTypes::FOREST.union(BasicLandTypes::PLAINS));
        assert_eq!(
            types.read(&words),
            BasicLandTypes::ISLAND.union(BasicLandTypes::PLAINS)
        );
    }

    /// Changes compose in order: red to blue then blue to green turns red into green, and a
    /// word that was blue before either is green too.
    #[test]
    fn changes_compose_in_order() {
        let words = Words::NONE
            .changing_color(Colors::RED, Colors::BLUE)
            .changing_color(Colors::BLUE, Colors::GREEN);
        assert_eq!(ColorWords::new(Colors::RED).read(&words), Colors::GREEN);
        assert_eq!(ColorWords::new(Colors::BLUE).read(&words), Colors::GREEN);
        let forest = BasicLandWord::of_subtype(Subtype::Forest).unwrap();
        let island = BasicLandWord::of_subtype(Subtype::Island).unwrap();
        let swamp = BasicLandWord::of_subtype(Subtype::Swamp).unwrap();
        let words = Words::NONE
            .changing_land_type(forest, island)
            .changing_land_type(island, swamp);
        assert_eq!(
            SubtypeWord::new(Subtype::Forest).read(&words),
            Subtype::Swamp
        );
        assert_eq!(
            SubtypeWord::new(Subtype::Island).read(&words),
            Subtype::Swamp
        );
    }

    /// A landwalk names a land type (CR 702.14a), so forestwalk whose Forest reads as Island
    /// is islandwalk, and the other keywords stay.
    #[test]
    fn a_landwalk_reads_through_its_land_type() {
        let forest = BasicLandWord::of_subtype(Subtype::Forest).unwrap();
        let island = BasicLandWord::of_subtype(Subtype::Island).unwrap();
        let words = Words::NONE.changing_land_type(forest, island);
        let printed = Keywords::FORESTWALK.union(Keywords::FLYING);
        assert_eq!(
            words.landwalk(printed),
            Keywords::ISLANDWALK.union(Keywords::FLYING)
        );
    }

    /// The ten words a text change chooses among are numbered, and only two words of one kind
    /// that differ make a change (Mind Bend's ruling: "It can't change a word to the same
    /// word.").
    #[test]
    fn words_are_replaced_by_words_of_their_kind() {
        for n in 0..TextWord::COUNT {
            let word = TextWord::of_number(n).unwrap();
            assert_eq!(word.number(), n);
            assert!(word.to(word).is_none());
        }
        let red = TextWord::Color(Colors::RED);
        let forest = TextWord::LandType(Subtype::Forest);
        let cave = TextWord::LandType(Subtype::Cave);
        assert!(red.to(forest).is_none());
        assert!(cave.to(forest).is_none());
        assert!(forest.to(cave).is_none());
        assert!(red.to(TextWord::Color(Colors::BLUE)).is_some());
        assert_eq!(forest.name(), "Forest");
    }
}
