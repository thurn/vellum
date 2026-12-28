//! One change of an object's text, packed ([`TextChange`]).

use super::BasicLandWord;
use crate::characteristics::{Colors, Subtype};

/// One change of an object's text ([CR 612.1]): every instance of one color word replaced with
/// another, of one basic land type word with another, or of one creature type word with another.
///
/// The two words in three bytes, twelve bits each: a color's place in [`Colors::EACH`] above
/// [`COLORS`], or a subtype's index in [`Subtype::ALL`]. A continuous effect has room for no more.
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextChange([u8; 3]);

/// The code of the first color word. Every subtype's index is below it.
const COLORS: usize = 0xf00;

/// The code of every color word at once, as a word to replace
/// ([`crate::Modification::ReadColorWordsAsChosen`]).
const EVERY_COLOR: usize = 0xfff;

const _: () = assert!(Subtype::ALL.len() <= COLORS);

/// The two words of a [`TextChange`], the replaced one first.
#[derive(Debug)]
pub(super) enum Replaced {
    /// Each a single color.
    Color(Colors, Colors),
    LandType(BasicLandWord, BasicLandWord),
    CreatureType(Subtype, Subtype),
    /// Whichever color a word named, replaced with this one.
    EveryColor(Colors),
}

impl TextChange {
    fn pack(from: usize, to: usize) -> Self {
        let [a, b, c, ..] = (from | to << 12).to_le_bytes();
        Self([a, b, c])
    }

    fn codes(self) -> (usize, usize) {
        let [a, b, c] = self.0.map(usize::from);
        (a | (b & 0xf) << 8, b >> 4 | c << 4)
    }

    /// The color word `from` replaced with `to`, each a single color.
    pub(super) fn of_colors(from: Colors, to: Colors) -> Self {
        let code = |color: Colors| COLORS + color.0.trailing_zeros() as usize;
        Self::pack(code(from), code(to))
    }

    /// "All instances of color words ... are changed to the chosen color word": whichever color a
    /// word named, it names `to`, a single color.
    pub fn of_every_color(to: Colors) -> Self {
        Self::pack(EVERY_COLOR, COLORS + to.0.trailing_zeros() as usize)
    }

    /// The subtype word `from` replaced with `to`: both basic land types or both creature types.
    pub fn of_subtypes(from: Subtype, to: Subtype) -> Self {
        Self::pack(from.index(), to.index())
    }

    /// The two words.
    pub(super) fn replaced(self) -> Replaced {
        let (from, to) = self.codes();
        if from == EVERY_COLOR {
            return Replaced::EveryColor(Colors::EACH[to - COLORS]);
        }
        if from >= COLORS {
            return Replaced::Color(Colors::EACH[from - COLORS], Colors::EACH[to - COLORS]);
        }
        let (from, to) = (Subtype::ALL[from], Subtype::ALL[to]);
        match (
            BasicLandWord::of_subtype(from),
            BasicLandWord::of_subtype(to),
        ) {
            (Some(from), Some(to)) => Replaced::LandType(from, to),
            _ => Replaced::CreatureType(from, to),
        }
    }
}

impl std::fmt::Debug for TextChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.replaced().fmt(f)
    }
}
