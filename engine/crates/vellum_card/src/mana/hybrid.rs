//! The hybrid symbols of a cost, and how many of its symbols are Phyrexian, in four bytes.

use super::Monocolored;
use crate::iterate::OneAtATime;
use crate::mana_notation::{
    COLORLESS_HYBRID, HYBRID_PHYREXIAN, MODE_SHIFT, MONOCOLORED_MODE, MOST_COLORLESS_HYBRID,
    PHYREXIAN_COLOR, PHYREXIAN_COLOR_SHIFT, PHYREXIAN_MODE, SNOW,
};

/// The bits that say how many {S} symbols there are.
const SNOW_COUNT: u32 = 0xFF;

/// Where the bits of the color that [`Hybrid::only_color`] gives begin, past every count that
/// [`PHYREXIAN_MODE`] keeps.
const ONLY_SHIFT: u32 = 8;

/// How many {S} symbols `word` counts, the word of a [`Hybrid`].
const fn snow_symbols(word: u32) -> u8 {
    if word >> MODE_SHIFT == PHYREXIAN_MODE && word & SNOW != 0 {
        let [count, ..] = (word & SNOW_COUNT).to_le_bytes();
        count
    } else {
        0
    }
}

/// The hybrid symbols of a cost ([CR 107.4e]): "Each one represents a cost that can be paid in
/// one of two ways, as represented by the two halves of the symbol. A hybrid symbol such as
/// {W/U} can be paid with either white or blue mana".
///
/// The four bytes keep [`super::ManaCost`] small enough for a decision's prompt (`Prompt`) and
/// an ability to keep their sizes. No printed cost has symbols of two of the five kinds below,
/// so the two top bits say which kind the other thirty count, with a flag that tells each of the
/// last two kinds from the second:
///
/// - Two-color symbols: three bits for each of the ten pairs of [`Hybrid::PAIRS`], up to seven
///   symbols of a pair. Figure of Destiny's six {R/W} are the most a printed cost has.
/// - Phyrexian symbols: how many there are, from 0 to 3 ([`Hybrid::phyrexian`]). The cost's
///   `symbols` hold them too, as symbols of their color, which is kept beside the count where
///   `symbols` have another color too ([`Hybrid::named_phyrexian_color`]). Or the one hybrid Phyrexian symbol of a
///   cost, such as {R/G/P} ([`Hybrid::phyrexian_pair`]), which `symbols` do not hold: it counts as
///   one two-color symbol of its pair until its payment is settled, so whatever pays a hybrid
///   symbol with mana pays it too.
/// - Monocolored symbols, such as {2/W}: a [`Monocolored`].
/// - Snow symbols, {S}: how many there are ([`Hybrid::snow`]). They are no hybrid symbols, and are
///   kept here because the cost has room for them nowhere else.
/// - Colorless hybrid symbols, such as {C/W}: how many of the symbols of each color are such
///   ([`Hybrid::colorless_hybrid`]). The cost's `symbols` hold them too, as symbols of their color,
///   so whatever reads its colors, its mana value or its devotion needs nothing more, and only a
///   payment asks whether {C} pays them as well.
///
/// Whether colorless mana may pay the cost's colored symbols ([`Hybrid::takes_colorless`]) is
/// kept here too, of a cost whose Phyrexian symbols are settled: the fourth value of the two top
/// bits is a cost of two-color symbols that says so, and in a count of Phyrexian symbols, which
/// needs two bits, [`Hybrid::COLORLESS_MONOCOLORED`] says that the rest are such a cost's
/// monocolored symbols.
///
/// A cost with none of them is four zero bytes, so a payment checks [`Hybrid::is_empty`] once
/// and goes on as for any other cost.
///
/// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Hybrid([u8; 4]);

/// Each pair with its count, such as `Hybrid { W/B: 2 }`, or each monocolored symbol with its
/// count, such as `Hybrid { 2/W: 3 }`.
impl std::fmt::Debug for Hybrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const LETTERS: [char; 5] = ['W', 'U', 'B', 'R', 'G'];
        f.write_str("Hybrid {")?;
        for (i, (pair, n)) in self.pairs().enumerate() {
            let mut halves = (0..5).filter(|&c| pair & (1 << c) != 0).map(|c| LETTERS[c]);
            let (a, b) = (halves.next().unwrap_or('?'), halves.next().unwrap_or('?'));
            let sep = if i == 0 { " " } else { ", " };
            write!(f, "{sep}{a}/{b}: {n}")?;
        }
        if self.has_monocolored() {
            self.monocolored().write_debug(f)?;
        }
        if self.snow() > 0 {
            write!(f, " S: {}", self.snow())?;
        }
        if self.has_colorless_hybrid() {
            for (color, letter) in LETTERS.into_iter().enumerate() {
                if self.colorless_hybrid(color) > 0 {
                    write!(f, " C/{letter}: {}", self.colorless_hybrid(color))?;
                }
            }
        }
        f.write_str(" }")
    }
}

// The color of the Phyrexian symbols shares no bit with what else the word may say beside
// `PHYREXIAN_MODE`.
const _: () = assert!(
    PHYREXIAN_COLOR
        & (Hybrid::PHYREXIAN_COUNT
            | Hybrid::PHYREXIAN_PAIR
            | HYBRID_PHYREXIAN
            | SNOW
            | Hybrid::COLORLESS_MONOCOLORED
            | !Hybrid::COUNTS)
        == 0
);

// Nor does the flag of snow symbols or their count with what tells the other kinds apart.
const _: () = assert!(
    SNOW & (Hybrid::PHYREXIAN_COUNT | Hybrid::PHYREXIAN_PAIR) == 0
        && (SNOW | SNOW_COUNT)
            & (HYBRID_PHYREXIAN | Hybrid::COLORLESS_MONOCOLORED | !Hybrid::COUNTS)
            == 0
);

// Nor does the flag of the one color whose mana can't pay {C}, or that color.
const _: () = assert!(
    Hybrid::ONLY_COLOR & (0b111 << ONLY_SHIFT) == 0
        && (Hybrid::ONLY_COLOR | 0b111 << ONLY_SHIFT)
            & (HYBRID_PHYREXIAN
                | SNOW
                | COLORLESS_HYBRID
                | Hybrid::COLORLESS_MONOCOLORED
                | Hybrid::PHYREXIAN_COUNT
                | PHYREXIAN_COLOR
                | !Hybrid::COUNTS)
            == 0
);

// Nor does the flag of colorless hybrid symbols or their counts.
const _: () = assert!(
    COLORLESS_HYBRID & (Hybrid::COLORLESS_HYBRID_COUNTS | PHYREXIAN_COLOR | SNOW_COUNT) == 0
        && Hybrid::ONLY_COLOR & Hybrid::COLORLESS_HYBRID_COUNTS == 0
        && (COLORLESS_HYBRID | Hybrid::COLORLESS_HYBRID_COUNTS)
            & (HYBRID_PHYREXIAN | SNOW | Hybrid::COLORLESS_MONOCOLORED | !Hybrid::COUNTS)
            == 0
);

impl Hybrid {
    pub const NONE: Hybrid = Hybrid([0; 4]);

    /// The ten pairs, each as a bit per [`super::ManaColor`] index, in the order Oracle text
    /// writes them: the allied pairs {W/U}, {U/B}, {B/R}, {R/G}, {G/W}, then the enemy pairs
    /// {W/B}, {U/R}, {B/G}, {R/W}, {G/U}.
    pub const PAIRS: [u8; 10] = crate::mana_notation::HYBRID_PAIRS;

    /// The most symbols of one pair it counts.
    pub const MOST: u8 = 7;

    /// The most Phyrexian symbols it counts.
    pub(super) const MOST_PHYREXIAN: u8 = 3;

    /// The bits below the two that say which kind of symbol it counts.
    const COUNTS: u32 = (1 << MODE_SHIFT) - 1;

    /// The two top bits of two-color symbols in a cost whose colored symbols colorless mana may
    /// pay.
    const COLORLESS_MODE: u32 = 3;

    /// Among the bits below [`PHYREXIAN_MODE`], that the others are the monocolored symbols of a
    /// cost whose colored symbols colorless mana may pay.
    /// It takes the highest bit of [`Monocolored`]'s least mana, which only a rule that makes
    /// spells cost at least 128 mana would need.
    const COLORLESS_MONOCOLORED: u32 = 1 << (MODE_SHIFT - 1);

    /// Among the bits below [`PHYREXIAN_MODE`], that the cost has no symbol kept here, and that mana
    /// of every color but one may pay its {C} symbols: the bits from [`ONLY_SHIFT`] say which.
    const ONLY_COLOR: u32 = 1 << 25;

    /// The bits that say how many symbols are Phyrexian.
    const PHYREXIAN_COUNT: u32 = 0b11;

    /// The bits that say how many symbols of each color are colorless hybrid ones.
    const COLORLESS_HYBRID_COUNTS: u32 = (1 << 15) - 1;

    /// The bits that say the pair of a hybrid Phyrexian symbol.
    const PHYREXIAN_PAIR: u32 = 0b1111;

    /// The pairs' counts, or 0 where it counts symbols of another kind.
    const fn word(self) -> u32 {
        let raw = self.raw();
        let mode = raw >> MODE_SHIFT;
        if mode == 0 || mode == Hybrid::COLORLESS_MODE {
            raw & Hybrid::COUNTS
        } else if let Some(pair) = self.phyrexian_pair() {
            1 << (3 * pair)
        } else {
            0
        }
    }

    /// The place in [`Hybrid::PAIRS`] of the colors of the cost's hybrid Phyrexian symbol
    /// ([CR 107.4f]), such as {R/G/P}, if it has one: "A hybrid Phyrexian mana symbol represents a
    /// cost that can be paid with one mana of either of its component colors or by paying 2 life."
    ///
    /// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
    #[inline]
    pub const fn phyrexian_pair(self) -> Option<u8> {
        let raw = self.raw();
        // Of the monocolored symbols kept under the same mode, the flag's bit is a count.
        if raw >> MODE_SHIFT == PHYREXIAN_MODE
            && raw & Hybrid::COLORLESS_MONOCOLORED == 0
            && raw & HYBRID_PHYREXIAN != 0
        {
            Some((raw & Hybrid::PHYREXIAN_PAIR) as u8)
        } else {
            None
        }
    }

    /// One hybrid Phyrexian symbol of the pair at `pair` in [`Hybrid::PAIRS`].
    pub(super) const fn of_phyrexian_pair(pair: u8) -> Hybrid {
        Hybrid::of_word((PHYREXIAN_MODE << MODE_SHIFT) | HYBRID_PHYREXIAN | pair as u32)
    }

    /// How many {S} symbols the cost has ([CR 107.4h]): "When used in a cost, the snow mana symbol
    /// {S} represents a cost that can be paid with one mana of any type produced by a snow source".
    ///
    /// [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
    #[inline]
    pub const fn snow(self) -> u8 {
        // Of the monocolored symbols kept under the same mode, the flag's bit is a count.
        if self.is_colorless_monocolored() {
            0
        } else {
            snow_symbols(self.raw())
        }
    }

    /// The same with `n` {S} symbols. They take the place of symbols of any other kind, as those
    /// take theirs, and with none, symbols of another kind stay.
    #[must_use]
    pub const fn with_snow(self, n: u8) -> Hybrid {
        if n > 0 {
            Hybrid::of_word((PHYREXIAN_MODE << MODE_SHIFT) | SNOW | n as u32)
        } else if self.snow() > 0 {
            Hybrid::NONE
        } else {
            self
        }
    }

    /// Whether some of the cost's colored symbols are colorless hybrid ones, such as {C/W}.
    #[inline]
    pub const fn has_colorless_hybrid(self) -> bool {
        let raw = self.raw();
        // Of the monocolored symbols kept under the same mode, the flag's bit is a count.
        raw >> MODE_SHIFT == PHYREXIAN_MODE
            && raw & Hybrid::COLORLESS_MONOCOLORED == 0
            && raw & COLORLESS_HYBRID != 0
    }

    /// How many symbols of the color at `color`, by [`super::ManaColor`] index, are colorless
    /// hybrid ones ([CR 107.4e]): "A hybrid mana symbol is also a colored mana symbol, even if one
    /// of its components is colorless." A payment that takes a symbol from the cost's `symbols`
    /// may leave this count higher than theirs, so [`super::ManaCost::colorless_payable`] is what
    /// a payment asks.
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    pub const fn colorless_hybrid(self, color: usize) -> u8 {
        if self.has_colorless_hybrid() && color < 5 {
            ((self.raw() >> (3 * color)) & 0b111) as u8
        } else {
            0
        }
    }

    /// The same where `counts` of the symbols of each color, W, U, B, R, G, are colorless hybrid
    /// ones, at most [`crate::mana_notation::MOST_COLORLESS_HYBRID`] of each. They take the place
    /// of symbols of any other kind, and with none, symbols of another kind stay.
    #[must_use]
    pub const fn with_colorless_hybrid(self, counts: [u8; 5]) -> Hybrid {
        let mut word = 0;
        let mut c = 0;
        while c < 5 {
            let n = if counts[c] > MOST_COLORLESS_HYBRID {
                MOST_COLORLESS_HYBRID
            } else {
                counts[c]
            };
            word |= (n as u32) << (3 * c);
            c += 1;
        }
        if word > 0 {
            Hybrid::of_word((PHYREXIAN_MODE << MODE_SHIFT) | COLORLESS_HYBRID | word)
        } else if self.has_colorless_hybrid() {
            Hybrid::NONE
        } else {
            self
        }
    }

    /// Whether its two top bits and the bit below them say that it is the monocolored symbols of
    /// a cost whose colored symbols colorless mana may pay.
    const fn is_colorless_monocolored(self) -> bool {
        let raw = self.raw();
        raw >> MODE_SHIFT == PHYREXIAN_MODE && raw & Hybrid::COLORLESS_MONOCOLORED != 0
    }

    /// Whether colorless mana may pay the colored symbols of the cost
    /// ([`super::ManaCost::paid_with_colorless`]).
    #[inline]
    pub const fn takes_colorless(self) -> bool {
        self.raw() >> MODE_SHIFT == Hybrid::COLORLESS_MODE || self.is_colorless_monocolored()
    }

    /// The same symbols, where colorless mana may pay the colored symbols of the cost if `takes`.
    /// It takes the place of a count of Phyrexian symbols, which are then ordinary symbols of
    /// their color.
    #[must_use]
    pub const fn with_colorless(self, takes: bool) -> Hybrid {
        // No word says both, and what is owed counts for more than which mana may pay it.
        if self.snow() > 0 {
            return self;
        }
        if self.has_monocolored() {
            let bits = self.monocolored().bits();
            return Hybrid::of_word(if takes {
                (PHYREXIAN_MODE << MODE_SHIFT) | Hybrid::COLORLESS_MONOCOLORED | bits
            } else {
                (MONOCOLORED_MODE << MODE_SHIFT) | bits
            });
        }
        if takes {
            Hybrid::of_word((Hybrid::COLORLESS_MODE << MODE_SHIFT) | self.word())
        } else if self.takes_colorless() {
            Hybrid::of_word(self.word())
        } else {
            self
        }
    }

    /// The color, by [`super::ManaColor`] index, whose mana alone can't pay the cost's {C} symbols
    /// ([`super::ManaCost::paid_only_as`]), where the cost says so.
    #[inline]
    pub const fn only_color(self) -> Option<u8> {
        let raw = self.raw();
        if raw >> MODE_SHIFT == PHYREXIAN_MODE
            && raw & Hybrid::ONLY_COLOR != 0
            && raw & (Hybrid::COLORLESS_MONOCOLORED | HYBRID_PHYREXIAN | SNOW | COLORLESS_HYBRID)
                == 0
        {
            Some(((raw >> ONLY_SHIFT) & 0b111) as u8)
        } else {
            None
        }
    }

    /// The same with `color` as its [`Hybrid::only_color`]. A cost with a hybrid, Phyrexian or
    /// snow symbol keeps that symbol instead, since no word says both. No printed cost has {C}
    /// beside one of those.
    #[must_use]
    pub const fn with_only_color(self, color: Option<u8>) -> Hybrid {
        match color {
            Some(color) if self.is_empty() => Hybrid::of_word(
                (PHYREXIAN_MODE << MODE_SHIFT)
                    | Hybrid::ONLY_COLOR
                    | ((color as u32) << ONLY_SHIFT),
            ),
            None if self.only_color().is_some() => Hybrid::NONE,
            _ => self,
        }
    }

    /// Whether both count the same symbols. `==` is not for a `const fn`.
    pub(super) const fn is_same_as(self, other: Hybrid) -> bool {
        self.raw() == other.raw()
    }

    /// The whole word, with the bits that say what it counts.
    const fn raw(self) -> u32 {
        u32::from_le_bytes(self.0)
    }

    /// How many of the cost's symbols are Phyrexian, from 0 to 3 (see
    /// [`super::ManaCost::phyrexian`]).
    #[inline]
    pub const fn phyrexian(self) -> u8 {
        let raw = self.raw();
        if raw >> MODE_SHIFT == PHYREXIAN_MODE
            && raw & (Hybrid::COLORLESS_MONOCOLORED | SNOW | COLORLESS_HYBRID) == 0
        {
            if raw & HYBRID_PHYREXIAN != 0 {
                return 1;
            }
            (raw & Hybrid::PHYREXIAN_COUNT) as u8
        } else {
            0
        }
    }

    /// The color of its Phyrexian symbols, by [`super::ManaColor`] index, where the cost has a
    /// colored symbol of another color too, as {W}{U}{B/P}{R}{G} has. None where they have the
    /// one color among the cost's symbols, and for a hybrid Phyrexian symbol:
    /// [`super::ManaCost::phyrexian_color`] answers for any cost.
    #[inline]
    pub const fn named_phyrexian_color(self) -> Option<u8> {
        if self.phyrexian() == 0 || self.phyrexian_pair().is_some() {
            return None;
        }
        // One more than the color, or 0 for none.
        let [named, ..] = ((self.raw() & PHYREXIAN_COLOR) >> PHYREXIAN_COLOR_SHIFT).to_le_bytes();
        match named {
            0 => None,
            named => Some(named - 1),
        }
    }

    /// The same with `color` as its [`Hybrid::named_phyrexian_color`], if it counts Phyrexian
    /// symbols.
    #[must_use]
    pub const fn naming_phyrexian_color(self, color: Option<u8>) -> Hybrid {
        if self.phyrexian() == 0 || self.phyrexian_pair().is_some() {
            return self;
        }
        let named = match color {
            Some(color) => (color as u32 + 1) << PHYREXIAN_COLOR_SHIFT,
            None => 0,
        };
        Hybrid::of_word((self.raw() & !PHYREXIAN_COLOR) | named)
    }

    /// The same with `n` Phyrexian symbols, at most three, of the same color. A cost with hybrid
    /// or snow symbols keeps those instead: its Phyrexian symbols are then ordinary symbols of their color. With none, a
    /// hybrid Phyrexian symbol is an ordinary hybrid one.
    #[must_use]
    pub const fn with_phyrexian(self, n: u8) -> Hybrid {
        if self.phyrexian_pair().is_some() {
            return if n == 0 {
                Hybrid::of_word(self.word())
            } else {
                self
            };
        }
        if self.has_pairs()
            || self.has_monocolored()
            || self.takes_colorless()
            || self.snow() > 0
            || self.has_colorless_hybrid()
            || self.only_color().is_some()
        {
            return self;
        }
        if n == 0 {
            return Hybrid::NONE;
        }
        let n = if n > Hybrid::MOST_PHYREXIAN {
            Hybrid::MOST_PHYREXIAN
        } else {
            n
        };
        // The word is 0 or counts Phyrexian symbols.
        let named = self.raw() & PHYREXIAN_COLOR;
        Hybrid::of_word((PHYREXIAN_MODE << MODE_SHIFT) | named | n as u32)
    }

    /// Whether it counts monocolored hybrid symbols.
    #[inline]
    pub const fn has_monocolored(self) -> bool {
        self.raw() >> MODE_SHIFT == MONOCOLORED_MODE || self.is_colorless_monocolored()
    }

    /// Its monocolored hybrid symbols, [`Monocolored::NONE`] where it has none.
    pub const fn monocolored(self) -> Monocolored {
        if self.has_monocolored() {
            Monocolored::of_bits(self.raw() & Hybrid::COUNTS & !Hybrid::COLORLESS_MONOCOLORED)
        } else {
            Monocolored::NONE
        }
    }

    /// The same with `symbols` as its monocolored hybrid symbols. They take the place of symbols
    /// of any other kind.
    #[must_use]
    pub const fn with_monocolored(self, symbols: Monocolored) -> Hybrid {
        let takes = self.takes_colorless();
        if !symbols.is_empty() {
            Hybrid::of_word((MONOCOLORED_MODE << MODE_SHIFT) | symbols.bits()).with_colorless(takes)
        } else if self.has_monocolored() {
            Hybrid::NONE.with_colorless(takes)
        } else {
            self
        }
    }

    /// The word [`crate::mana_notation::read`] makes of the symbols.
    pub(super) const fn of_word(word: u32) -> Hybrid {
        Hybrid(word.to_le_bytes())
    }

    /// The index in [`Hybrid::PAIRS`] of the pair of `colors`, two bits of
    /// [`super::ManaColor`] indices.
    pub const fn pair(colors: u8) -> Option<usize> {
        let mut i = 0;
        while i < Hybrid::PAIRS.len() {
            if Hybrid::PAIRS[i] == colors {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    /// Whether it has no symbol of any kind, and colorless mana pays no colored symbol: the one test a payment makes before it goes on as
    /// for a cost of no hybrid symbol. A cost with Phyrexian symbols and no pair takes the
    /// paths of hybrid costs, which find no pair in it.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.raw() == 0
    }

    /// Whether it counts a symbol of some pair.
    pub const fn has_pairs(self) -> bool {
        self.word() != 0
    }

    /// How many symbols of the pair at `pair` in [`Hybrid::PAIRS`] it has.
    pub const fn count(self, pair: usize) -> u8 {
        ((self.word() >> (3 * pair)) & 0b111) as u8
    }

    /// The same with `n` symbols of the pair at `pair`, at most [`Hybrid::MOST`]. The pairs take
    /// the place of a count of Phyrexian symbols, as [`Hybrid::with_phyrexian`] says.
    #[must_use]
    pub const fn with_count(self, pair: usize, n: u8) -> Hybrid {
        let n = if n > Hybrid::MOST { Hybrid::MOST } else { n };
        let shift = 3 * pair;
        let word = (self.word() & !(0b111 << shift)) | ((n as u32) << shift);
        if word == 0 && !self.has_pairs() {
            return self;
        }
        Hybrid::of_word(word).with_colorless(self.takes_colorless())
    }

    /// The least mana that pays its symbols: one for each symbol of a pair or {S}, and for monocolored
    /// symbols [`Monocolored::least_mana`]. The pairs' low, middle and high bits are each
    /// counted at once.
    pub const fn total(self) -> u32 {
        const LOW: u32 = 0b001_001_001_001_001_001_001_001_001_001;
        if self.has_monocolored() {
            return self.monocolored().least_mana() as u32;
        }
        if self.snow() > 0 {
            return self.snow() as u32;
        }
        let word = self.word();
        (word & LOW).count_ones()
            + 2 * (word & (LOW << 1)).count_ones()
            + 4 * (word & (LOW << 2)).count_ones()
    }

    /// What its symbols add to a mana value ([CR 202.3f]): one for each symbol of a pair or {S}, and
    /// two for each monocolored one.
    ///
    /// [CR 202.3f]: https://yawgatog.com/resources/magic-rules/#R2023f
    #[cold]
    #[inline(never)]
    pub(super) fn mana_value(self) -> u8 {
        if self.has_monocolored() {
            return 2 * self.monocolored().symbols();
        }
        // At most seven of each of ten pairs.
        u8::try_from(self.total()).unwrap_or(u8::MAX)
    }

    /// The colors of its symbols, a bit per [`super::ManaColor`] index.
    pub const fn colors(self) -> u8 {
        if self.is_empty() {
            return 0;
        }
        if self.has_monocolored() {
            return self.monocolored().colors();
        }
        let mut bits = 0;
        let mut i = 0;
        while i < Hybrid::PAIRS.len() {
            if self.count(i) > 0 {
                bits |= Hybrid::PAIRS[i];
            }
            i += 1;
        }
        bits
    }

    /// [`Hybrid::total`], out of line: the costs a game with no hybrid symbol pays read only
    /// [`Hybrid::is_empty`].
    #[cold]
    #[inline(never)]
    pub(super) fn total_cold(self) -> u32 {
        self.total()
    }

    /// Both costs' hybrid symbols without the colors of the others, which
    /// [`super::ManaCost::hybrid_plus`] reads too, since only they may tell the color of the
    /// Phyrexian ones: each pair's count at most [`Hybrid::MOST`] and their Phyrexian
    /// symbols at most three, with the generic mana of those it can't hold beside the others.
    ///
    /// No printed cost has symbols of two kinds, but two costs added together may. Then a
    /// Phyrexian symbol is an ordinary symbol of its color, and a monocolored symbol beside
    /// another kind is the generic mana of its other half, which any payment of that much mana
    /// makes ([CR 107.4e]): "a monocolored hybrid symbol such as {2/B} can be paid with either
    /// one black mana or two mana of any type". Beside {S}, a symbol of a pair is one generic mana,
    /// since the pair can't be kept.
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    #[must_use]
    pub const fn plus(self, other: Hybrid) -> (Hybrid, u8) {
        debug_assert!(
            !self.takes_colorless()
                && !other.takes_colorless()
                && self.only_color().is_none()
                && other.only_color().is_none(),
            "which mana pays a cost is said of its total"
        );
        if other.is_empty() {
            return (self, 0);
        }
        if self.is_empty() {
            return (other, 0);
        }
        if self.has_colorless_hybrid() || other.has_colorless_hybrid() {
            return (self.plus_colorless_hybrid(other), 0);
        }
        if self.snow() > 0 || other.snow() > 0 {
            return self.plus_snow(other);
        }
        if self.has_monocolored() || other.has_monocolored() {
            return self.plus_monocolored(other);
        }
        if !self.has_pairs() && !other.has_pairs() {
            return (self.with_phyrexian(self.phyrexian() + other.phyrexian()), 0);
        }
        let mut sum = Hybrid::NONE;
        let mut i = 0;
        while i < Hybrid::PAIRS.len() {
            sum = sum.with_count(i, self.count(i) + other.count(i));
            i += 1;
        }
        (sum, 0)
    }

    /// [`Hybrid::plus`] where one of them has colorless hybrid symbols and neither is empty. Beside
    /// symbols of another kind, those are ordinary symbols of their color.
    const fn plus_colorless_hybrid(self, other: Hybrid) -> Hybrid {
        if !self.has_colorless_hybrid() {
            return self;
        }
        if !other.has_colorless_hybrid() {
            return other;
        }
        let mut counts = [0; 5];
        let mut c = 0;
        while c < 5 {
            counts[c] = self.colorless_hybrid(c) + other.colorless_hybrid(c);
            c += 1;
        }
        Hybrid::NONE.with_colorless_hybrid(counts)
    }

    /// [`Hybrid::plus`] where one of them has {S} symbols and neither is empty.
    const fn plus_snow(self, other: Hybrid) -> (Hybrid, u8) {
        let sum = Hybrid::NONE.with_snow(self.snow().saturating_add(other.snow()));
        let rest = if self.snow() == 0 { self } else { other };
        let generic = if rest.has_monocolored() {
            rest.monocolored().as_generic()
        } else if rest.snow() > 0 {
            0
        } else {
            // At most seven of each of ten pairs.
            let [generic, ..] = rest.total().to_le_bytes();
            generic
        };
        (sum, generic)
    }

    /// [`Hybrid::plus`] where one of them has monocolored symbols and neither is empty.
    const fn plus_monocolored(self, other: Hybrid) -> (Hybrid, u8) {
        if !self.has_monocolored() {
            return (self, other.monocolored().as_generic());
        }
        if !other.has_monocolored() {
            return (other, self.monocolored().as_generic());
        }
        let (sum, generic) = self.monocolored().plus(other.monocolored());
        (Hybrid::NONE.with_monocolored(sum), generic)
    }

    /// Each pair it has symbols of, as a bit per [`super::ManaColor`] index, with how many.
    pub fn pairs(self) -> impl Iterator<Item = (u8, u8)> {
        OneAtATime(
            (0..Hybrid::PAIRS.len())
                .map(move |i| (Hybrid::PAIRS[i], self.count(i)))
                .filter(|&(_, n)| n > 0),
        )
    }

    /// Subtracts the pair counts in `paid`.
    ///
    /// # Panics
    ///
    /// If any pair has been overpaid.
    #[must_use]
    pub fn after_paying(self, paid: Hybrid) -> Hybrid {
        let mut remaining = self;
        for (colors, count) in paid.pairs() {
            let index = Hybrid::pair(colors).expect("a hybrid pair");
            remaining = remaining.with_count(index, self.count(index) - count);
        }
        remaining
    }

    /// The same with one symbol of `colors`' pair fewer.
    ///
    /// # Panics
    ///
    /// If it has no symbol of that pair.
    #[must_use]
    pub fn without_one(self, colors: u8) -> Hybrid {
        let pair = Hybrid::pair(colors).expect("a hybrid pair");
        let n = self.count(pair);
        assert!(n > 0, "a hybrid symbol of the pair");
        self.with_count(pair, n - 1)
    }
}
