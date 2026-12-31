//! Symbol storage for printed costs and costs that grow during payment.

use std::fmt::Debug;
use std::hash::Hash;
use std::ops::SubAssign;

use super::{Hybrid, ManaCost, Monocolored};

/// The count of one colored or colorless symbol and its matching hybrid storage.
pub trait SymbolCount:
    Copy
    + Debug
    + Default
    + Ord
    + Hash
    + Send
    + Sync
    + From<u8>
    + Into<u64>
    + TryFrom<u64>
    + SubAssign
    + 'static
{
    const NO_SYMBOLS: Self;
    type Hybrid: HybridCounts;

    fn from_printed<N>(cost: ManaCost<N>) -> ManaCost<N, Self>;
    fn total_symbols<N>(cost: ManaCost<N, Self>) -> u64;
}

impl SymbolCount for u8 {
    const NO_SYMBOLS: Self = 0;
    type Hybrid = Hybrid;

    #[inline]
    fn from_printed<N>(cost: ManaCost<N>) -> ManaCost<N, Self> {
        cost
    }

    #[inline]
    fn total_symbols<N>(cost: ManaCost<N, Self>) -> u64 {
        u64::from(cost.symbol_count())
    }
}

impl SymbolCount for u64 {
    const NO_SYMBOLS: Self = 0;
    type Hybrid = WideHybrid;

    fn from_printed<N>(cost: ManaCost<N>) -> ManaCost<N, Self> {
        cost.try_map_symbols()
            .expect("printed symbols fit in a payment")
    }

    fn total_symbols<N>(cost: ManaCost<N, Self>) -> u64 {
        let single = cost.symbols.into_iter().fold(0, u64::saturating_add);
        single.saturating_add(cost.hybrid.total())
    }
}

/// The hybrid requirements of a mana payment, in the order of [`Hybrid::PAIRS`].
pub trait HybridCounts: Copy + Debug + Eq + Default + Hash + Send + Sync + 'static {
    const MAX_PER_PAIR: u64;
    fn is_empty(self) -> bool;
    fn has_pairs(self) -> bool;
    fn phyrexian(self) -> u8;
    #[must_use]
    fn with_phyrexian(self, count: u8) -> Self;
    /// The color of its Phyrexian symbols where the cost has another color too
    /// ([`Hybrid::named_phyrexian_color`]).
    fn named_phyrexian_color(self) -> Option<u8>;
    /// The same with `color` as its [`HybridCounts::named_phyrexian_color`].
    #[must_use]
    fn naming_phyrexian_color(self, color: Option<u8>) -> Self;
    /// The pair of its hybrid Phyrexian symbol ([`Hybrid::phyrexian_pair`]).
    fn phyrexian_pair(self) -> Option<u8>;
    /// One hybrid Phyrexian symbol of the pair at `pair`.
    fn of_phyrexian_pair(pair: u8) -> Self;
    fn has_monocolored(self) -> bool;
    fn monocolored(self) -> Monocolored;
    /// The same with these monocolored symbols, which take the place of any others.
    #[must_use]
    fn with_monocolored(self, symbols: Monocolored) -> Self;
    /// How many {S} symbols there are ([`Hybrid::snow`]).
    fn snow(self) -> u8;
    /// The same with `n` {S} symbols, which take the place of any others.
    #[must_use]
    fn with_snow(self, n: u8) -> Self;
    /// Whether some of the cost's colored symbols are colorless hybrid ones
    /// ([`Hybrid::has_colorless_hybrid`]).
    fn has_colorless_hybrid(self) -> bool;
    /// How many symbols of the color at `color` are colorless hybrid ones
    /// ([`Hybrid::colorless_hybrid`]).
    fn colorless_hybrid(self, color: usize) -> u8;
    /// The same where `counts` of the symbols of each color are colorless hybrid ones
    /// ([`Hybrid::with_colorless_hybrid`]).
    #[must_use]
    fn with_colorless_hybrid(self, counts: [u8; 5]) -> Self;
    /// Whether colorless mana may pay the colored symbols of the cost
    /// ([`ManaCost::paid_with_colorless`]).
    fn takes_colorless(self) -> bool;
    #[must_use]
    fn with_colorless(self, takes: bool) -> Self;
    /// The color whose mana alone can't pay the cost's {C} symbols ([`Hybrid::only_color`]).
    fn only_color(self) -> Option<u8>;
    #[must_use]
    fn with_only_color(self, color: Option<u8>) -> Self;
    fn count(self, pair: usize) -> u64;
    fn try_with_count(self, pair: usize, count: u64) -> Option<Self>;
    fn colors(self) -> u8;
    /// The least mana that pays its symbols ([`Hybrid::total`]).
    fn total(self) -> u64;

    fn pairs(self) -> impl Iterator<Item = (u8, u64)> {
        Hybrid::PAIRS
            .into_iter()
            .enumerate()
            .filter_map(move |(index, pair)| {
                let count = self.count(index);
                (count != 0).then_some((pair, count))
            })
    }

    #[must_use]
    fn after_paying(mut self, paid: Hybrid) -> Self {
        for (colors, count) in paid.pairs() {
            let index = Hybrid::pair(colors).expect("a hybrid pair");
            self = self
                .try_with_count(index, self.count(index) - u64::from(count))
                .expect("a smaller count fits");
        }
        self
    }

    #[must_use]
    fn without_one(self, colors: u8) -> Self {
        let index = Hybrid::pair(colors).expect("a hybrid pair");
        self.try_with_count(index, self.count(index) - 1)
            .expect("a smaller count fits")
    }
}

impl HybridCounts for Hybrid {
    const MAX_PER_PAIR: u64 = Hybrid::MOST as u64;

    #[inline]
    fn is_empty(self) -> bool {
        self.is_empty()
    }
    #[inline]
    fn has_pairs(self) -> bool {
        self.has_pairs()
    }
    #[inline]
    fn phyrexian(self) -> u8 {
        self.phyrexian()
    }
    #[inline]
    fn with_phyrexian(self, count: u8) -> Self {
        self.with_phyrexian(count)
    }
    #[inline]
    fn named_phyrexian_color(self) -> Option<u8> {
        self.named_phyrexian_color()
    }
    #[inline]
    fn naming_phyrexian_color(self, color: Option<u8>) -> Self {
        self.naming_phyrexian_color(color)
    }
    #[inline]
    fn phyrexian_pair(self) -> Option<u8> {
        self.phyrexian_pair()
    }
    fn of_phyrexian_pair(pair: u8) -> Self {
        Hybrid::of_phyrexian_pair(pair)
    }
    #[inline]
    fn has_monocolored(self) -> bool {
        self.has_monocolored()
    }
    fn monocolored(self) -> Monocolored {
        self.monocolored()
    }
    fn with_monocolored(self, symbols: Monocolored) -> Self {
        self.with_monocolored(symbols)
    }
    #[inline]
    fn snow(self) -> u8 {
        self.snow()
    }
    fn with_snow(self, n: u8) -> Self {
        self.with_snow(n)
    }
    #[inline]
    fn has_colorless_hybrid(self) -> bool {
        self.has_colorless_hybrid()
    }
    fn colorless_hybrid(self, color: usize) -> u8 {
        self.colorless_hybrid(color)
    }
    fn with_colorless_hybrid(self, counts: [u8; 5]) -> Self {
        self.with_colorless_hybrid(counts)
    }
    #[inline]
    fn takes_colorless(self) -> bool {
        self.takes_colorless()
    }
    fn with_colorless(self, takes: bool) -> Self {
        self.with_colorless(takes)
    }
    #[inline]
    fn only_color(self) -> Option<u8> {
        self.only_color()
    }
    fn with_only_color(self, color: Option<u8>) -> Self {
        self.with_only_color(color)
    }
    fn count(self, pair: usize) -> u64 {
        u64::from(self.count(pair))
    }
    fn try_with_count(self, pair: usize, count: u64) -> Option<Self> {
        let count = u8::try_from(count).ok()?;
        (count <= Self::MOST).then(|| self.with_count(pair, count))
    }
    #[inline]
    fn colors(self) -> u8 {
        self.colors()
    }
    #[inline]
    fn total(self) -> u64 {
        u64::from(self.total_cold())
    }

    fn pairs(self) -> impl Iterator<Item = (u8, u64)> {
        self.pairs().map(|(pair, count)| (pair, u64::from(count)))
    }

    fn after_paying(self, paid: Hybrid) -> Self {
        self.after_paying(paid)
    }

    fn without_one(self, colors: u8) -> Self {
        self.without_one(colors)
    }
}

/// A payment may require more hybrid symbols than a printed cost holds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct WideHybrid {
    counts: [u64; 10],
    /// How many symbols are Phyrexian, from 0 to 3, in the low four bits. The high four are one
    /// more than their color where the cost has another color too, else 0.
    phyrexian: u8,
    /// The pair of its hybrid Phyrexian symbol, which `counts` count too, in bytes the struct
    /// would otherwise leave unused.
    phyrexian_pair: Option<u8>,
    /// Its monocolored, snow or colorless hybrid symbols alone, as a printed cost holds them, in
    /// bytes the struct would otherwise leave unused.
    monocolored: Hybrid,
    takes_colorless: bool,
}

const _: () = assert!(size_of::<WideHybrid>() == 11 * size_of::<u64>());

impl WideHybrid {
    /// Where the color begins in `phyrexian`.
    const COLOR_SHIFT: u32 = 4;
    /// The bits of `phyrexian` that count.
    const COUNT: u8 = (1 << Self::COLOR_SHIFT) - 1;
}

impl HybridCounts for WideHybrid {
    const MAX_PER_PAIR: u64 = u64::MAX;

    fn is_empty(self) -> bool {
        self.phyrexian == 0
            && self.monocolored.is_empty()
            && !self.takes_colorless
            && !self.has_pairs()
    }
    fn has_pairs(self) -> bool {
        // An OR of the counts, not `!= [0; 10]`, which compiles to a call to `bcmp` that
        // musl runs a byte at a time: the rich mana solver asks this of every plan it walks.
        self.counts.iter().fold(0, |any, &n| any | n) != 0
    }
    fn phyrexian(self) -> u8 {
        self.phyrexian & Self::COUNT
    }
    fn with_phyrexian(mut self, count: u8) -> Self {
        if self.phyrexian_pair.is_some() {
            self.phyrexian = count.min(1);
            self.phyrexian_pair = self.phyrexian_pair.filter(|_| count > 0);
        } else if count == 0 {
            self.phyrexian = 0;
        } else {
            self.phyrexian = (self.phyrexian & !Self::COUNT) | count.min(Hybrid::MOST_PHYREXIAN);
        }
        self
    }
    fn named_phyrexian_color(self) -> Option<u8> {
        (self.phyrexian >> Self::COLOR_SHIFT).checked_sub(1)
    }
    fn naming_phyrexian_color(mut self, color: Option<u8>) -> Self {
        if self.phyrexian() > 0 && self.phyrexian_pair.is_none() {
            let named = color.map_or(0, |color| color + 1);
            self.phyrexian = self.phyrexian() | (named << Self::COLOR_SHIFT);
        }
        self
    }
    fn phyrexian_pair(self) -> Option<u8> {
        self.phyrexian_pair
    }
    fn of_phyrexian_pair(pair: u8) -> Self {
        let mut counts = [0; 10];
        counts[usize::from(pair)] = 1;
        WideHybrid {
            counts,
            phyrexian: 1,
            phyrexian_pair: Some(pair),
            ..WideHybrid::default()
        }
    }
    fn has_monocolored(self) -> bool {
        self.monocolored.has_monocolored()
    }
    fn monocolored(self) -> Monocolored {
        self.monocolored.monocolored()
    }
    fn with_monocolored(mut self, symbols: Monocolored) -> Self {
        self.monocolored = self.monocolored.with_monocolored(symbols);
        self
    }
    fn snow(self) -> u8 {
        self.monocolored.snow()
    }
    fn with_snow(mut self, n: u8) -> Self {
        self.monocolored = self.monocolored.with_snow(n);
        self
    }
    fn has_colorless_hybrid(self) -> bool {
        self.monocolored.has_colorless_hybrid()
    }
    fn colorless_hybrid(self, color: usize) -> u8 {
        self.monocolored.colorless_hybrid(color)
    }
    fn with_colorless_hybrid(mut self, counts: [u8; 5]) -> Self {
        self.monocolored = self.monocolored.with_colorless_hybrid(counts);
        self
    }
    fn takes_colorless(self) -> bool {
        self.takes_colorless
    }
    fn with_colorless(mut self, takes: bool) -> Self {
        self.takes_colorless = takes;
        self
    }
    fn only_color(self) -> Option<u8> {
        self.monocolored.only_color()
    }
    fn with_only_color(mut self, color: Option<u8>) -> Self {
        self.monocolored = self.monocolored.with_only_color(color);
        self
    }
    fn count(self, pair: usize) -> u64 {
        self.counts[pair]
    }
    fn try_with_count(mut self, pair: usize, count: u64) -> Option<Self> {
        // As in [`Hybrid::with_count`], a hybrid Phyrexian symbol is then an ordinary one.
        if self.phyrexian_pair.take().is_some() {
            self.phyrexian = 0;
        }
        self.counts[pair] = count;
        Some(self)
    }
    fn colors(self) -> u8 {
        (self.pairs()).fold(self.monocolored.colors(), |colors, (pair, _)| colors | pair)
    }
    fn total(self) -> u64 {
        let monocolored = u64::from(self.monocolored.total());
        (self.counts.into_iter()).fold(monocolored, u64::saturating_add)
    }
}

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// Converts a payment's symbols between layouts, checking that every count fits.
    pub fn try_map_symbols<T: SymbolCount + TryFrom<u64>>(self) -> Option<ManaCost<N, T>> {
        let mut symbols = [T::NO_SYMBOLS; 6];
        for (dest, from) in symbols.iter_mut().zip(self.symbols) {
            *dest = T::try_from(from.into()).ok()?;
        }
        let mut hybrid = T::Hybrid::default()
            .with_phyrexian(self.phyrexian())
            .naming_phyrexian_color(self.hybrid.named_phyrexian_color());
        if let Some(pair) = self.hybrid.phyrexian_pair() {
            hybrid = T::Hybrid::of_phyrexian_pair(pair);
        } else if self.hybrid.has_pairs() {
            for pair in 0..Hybrid::PAIRS.len() {
                hybrid = hybrid.try_with_count(pair, self.hybrid.count(pair))?;
            }
        }
        if self.hybrid.has_monocolored() {
            hybrid = hybrid.with_monocolored(self.hybrid.monocolored());
        }
        if self.hybrid.snow() > 0 {
            hybrid = hybrid.with_snow(self.hybrid.snow());
        }
        if self.hybrid.has_colorless_hybrid() {
            let counts = std::array::from_fn(|color| self.hybrid.colorless_hybrid(color));
            hybrid = hybrid.with_colorless_hybrid(counts);
        }
        if self.hybrid.takes_colorless() {
            hybrid = hybrid.with_colorless(true);
        }
        if let Some(color) = self.hybrid.only_color() {
            hybrid = hybrid.with_only_color(Some(color));
        }
        Some(ManaCost {
            generic: self.generic,
            symbols,
            x: self.x,
            hybrid,
        })
    }

    /// A compact description for a prompt. The payment itself keeps its exact counts.
    pub fn prompt_cost(self) -> ManaCost
    where
        N: Into<u64>,
    {
        let clamp = |n| u8::try_from(n).unwrap_or(u8::MAX);
        let mut hybrid = Hybrid::NONE
            .with_phyrexian(self.phyrexian())
            .naming_phyrexian_color(self.hybrid.named_phyrexian_color());
        if let Some(pair) = self.hybrid.phyrexian_pair() {
            hybrid = Hybrid::of_phyrexian_pair(pair);
        } else if self.hybrid.has_pairs() {
            for pair in 0..Hybrid::PAIRS.len() {
                hybrid = hybrid.with_count(pair, clamp(self.hybrid.count(pair)));
            }
        }
        if self.hybrid.has_monocolored() {
            hybrid = hybrid.with_monocolored(self.hybrid.monocolored());
        }
        if self.hybrid.snow() > 0 {
            hybrid = hybrid.with_snow(self.hybrid.snow());
        }
        if self.hybrid.has_colorless_hybrid() {
            let counts = std::array::from_fn(|color| self.hybrid.colorless_hybrid(color));
            hybrid = hybrid.with_colorless_hybrid(counts);
        }
        if self.hybrid.takes_colorless() {
            hybrid = hybrid.with_colorless(true);
        }
        if let Some(color) = self.hybrid.only_color() {
            hybrid = hybrid.with_only_color(Some(color));
        }
        ManaCost {
            generic: clamp(self.generic.into()),
            symbols: self.symbols.map(|n| clamp(n.into())),
            x: self.x,
            hybrid,
        }
    }
}

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// This cost as a player pays it who may spend mana of `color` as though it were mana of any
    /// color ([CR 609.4b]): each symbol of another color becomes the hybrid symbol of the two, so
    /// that one mana of either color pays it ([CR 107.4e]). `{C}` symbols are untouched, since
    /// colorless is no color (see CR 107.4c). A cost can't say that three colors pay a symbol, nor
    /// keep two-color symbols beside {S}, monocolored ones or colorless hybrid ones, so those
    /// symbols stay as they are, as do the symbols past the most of one pair that a cost counts:
    /// [`ManaCost::ways_with_color_as_any`] gives the costs that together say what pays them.
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    #[must_use]
    pub fn with_color_as_any(mut self, color: super::ManaColor) -> Self {
        let own = color as usize;
        if self.keeps_pairs(own) {
            for other in (0..COLORS).filter(|&other| other != own) {
                self.pair_with(own, other);
            }
        }
        self
    }

    /// The costs that this one can be paid as by a player who may spend mana of `color` as though it
    /// were mana of any color ([CR 609.4b]): the cost is paid when one of them is. The first is
    /// [`ManaCost::with_color_as_any`], and each other one asks for mana of `color` in place of some
    /// of the symbols which that leaves as they are. `{R/W}{R/W}` where blue mana pays any color is
    /// `{R/W}{R/W}`, `{U}{R/W}` or `{U}{U}`, and `{2/W}` is `{2/W}` or `{2/U}`. The ways to pay the
    /// first of them are those to pay this cost.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    pub fn ways_with_color_as_any(self, color: super::ManaColor) -> impl Iterator<Item = Self>
    where
        N: Copy,
    {
        let own = color as usize;
        let first = self.with_color_as_any(color);
        first.ways_replacing(
            std::array::from_fn(|kind| first.replaceable(kind, own)),
            own,
        )
    }

    /// This cost as a player pays it who may spend mana of `from` as though it were mana of any of the
    /// colors in `to` ([CR 609.4b]): each symbol of those becomes the hybrid symbol of the two colors. The symbols
    /// that a cost can't write so stay as they are, as they do for [`ManaCost::with_color_as_any`]:
    /// [`ManaCost::ways_with_color_as`] gives the costs that together say what pays them.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    #[must_use]
    pub fn with_color_as(mut self, from: super::ManaColor, to: crate::Colors) -> Self {
        let own = from as usize;
        if self.keeps_pairs(own) {
            for other in (0..COLORS).filter(|&other| other != own && to.0 & (1 << other) != 0) {
                self.pair_with(own, other);
            }
        }
        self
    }

    /// The costs that this one can be paid as by a player who may spend mana of `from` as though it
    /// were mana of any of the colors in `to` ([CR 609.4b]): the cost is paid when one of them is. The first is
    /// [`ManaCost::with_color_as`], and each other one asks for mana of `from` in place of some of the
    /// symbols that mana of `to` pays and that the first leaves as they are. Where white mana may be
    /// spent as red mana, `{R/G}` is `{R/G}` or `{W}`, and `{2/R}` is `{2/R}` or `{2/W}`.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    pub fn ways_with_color_as(
        self,
        from: super::ManaColor,
        to: crate::Colors,
    ) -> impl Iterator<Item = Self>
    where
        N: Copy,
    {
        let own = from as usize;
        let first = self.with_color_as(from, to);
        first.ways_replacing(
            std::array::from_fn(|kind| {
                if (0..COLORS).any(|of| of != own && to.0 & (1 << of) != 0 && pays_kind(kind, of)) {
                    first.replaceable(kind, own)
                } else {
                    0
                }
            }),
            own,
        )
    }

    /// Whether it can keep two-color symbols that mana of the color at `own` pays: not beside {S},
    /// monocolored symbols or colorless hybrid ones.
    fn keeps_pairs(&self, own: usize) -> bool {
        own < COLORS
            && self.hybrid.snow() == 0
            && !self.hybrid.has_monocolored()
            && !self.hybrid.has_colorless_hybrid()
    }

    /// Turns the plain symbols of the color at `other` into hybrid symbols of it and the color at
    /// `own`, as many as a cost counts of one pair.
    fn pair_with(&mut self, own: usize, other: usize) {
        let count: u64 = self.symbols[other].into();
        if count == 0 || other >= COLORS {
            return;
        }
        let pair = Hybrid::pair(1 << own | 1 << other).expect("two colors make a pair");
        let had = self.hybrid.count(pair);
        let moved = count.min(S::Hybrid::MAX_PER_PAIR.saturating_sub(had));
        if let Some(hybrid) = self.hybrid.try_with_count(pair, had + moved)
            && let Ok(left) = S::try_from(count - moved)
        {
            self.hybrid = hybrid;
            self.symbols[other] = left;
        }
    }

    /// This cost, and then each cost that asks for mana of the color at `own` in place of some of its
    /// symbols, at most `most` of each kind ([`REPLACEABLE`]).
    fn ways_replacing(self, most: [u64; REPLACEABLE], own: usize) -> impl Iterator<Item = Self>
    where
        N: Copy,
    {
        let none = Some([0u64; REPLACEABLE]);
        std::iter::successors(none, move |taken| {
            // The next of the numbers of each kind to replace, counted up from the first kind.
            let mut next = *taken;
            let kind = (0..REPLACEABLE).find(|&kind| next[kind] < most[kind])?;
            next[..kind].fill(0);
            next[kind] += 1;
            Some(next)
        })
        .filter_map(move |taken| {
            (taken.into_iter().enumerate())
                .filter(|&(_, n)| n > 0)
                .try_fold(self, |cost, (kind, n)| cost.replacing(kind, n, own))
        })
    }

    /// How many symbols of `kind` ([`REPLACEABLE`]) it has that mana of the color at `own` does not
    /// pay as they are written.
    fn replaceable(&self, kind: usize, own: usize) -> u64 {
        if own >= COLORS {
            0
        } else if kind < COLORS {
            if kind == own {
                0
            } else {
                self.symbols[kind].into()
            }
        } else if kind < 2 * COLORS {
            let color = kind - COLORS;
            if color == own || !self.hybrid.has_monocolored() {
                0
            } else {
                self.hybrid.monocolored().count(color).into()
            }
        } else {
            let pair = kind - 2 * COLORS;
            if Hybrid::PAIRS[pair] & (1 << own) != 0 {
                0
            } else {
                self.hybrid.count(pair)
            }
        }
    }

    /// The same with `n` of its symbols of `kind` ([`REPLACEABLE`]) asking for the color at `own`:
    /// a monocolored one as the monocolored symbol of that color. `None` where it can't count them.
    fn replacing(mut self, kind: usize, n: u64, own: usize) -> Option<Self> {
        if (COLORS..2 * COLORS).contains(&kind) {
            let n = u8::try_from(n).ok()?;
            let symbols = (self.hybrid.monocolored()).recolored(kind - COLORS, own, n)?;
            self.hybrid = self.hybrid.with_monocolored(symbols);
            return Some(self);
        }
        if kind < COLORS {
            self.symbols[kind] = S::try_from(self.symbols[kind].into().checked_sub(n)?).ok()?;
            if self.hybrid.has_colorless_hybrid() {
                // The plain symbols are replaced first. No symbol added below is a hybrid one.
                let counts = std::array::from_fn(|color| {
                    u8::try_from(self.colorless_payable(color)).unwrap_or(u8::MAX)
                });
                self.hybrid = self.hybrid.with_colorless_hybrid(counts);
            }
        } else {
            let pair = kind - 2 * COLORS;
            let left = self.hybrid.count(pair).checked_sub(n)?;
            self.hybrid = self.hybrid.try_with_count(pair, left)?;
        }
        self.symbols[own] = S::try_from(self.symbols[own].into().checked_add(n)?).ok()?;
        Some(self)
    }
}

/// The number of colors.
const COLORS: usize = 5;

/// Whether mana of the color at `color` pays a symbol of `kind` ([`REPLACEABLE`]).
fn pays_kind(kind: usize, color: usize) -> bool {
    match kind.checked_sub(2 * COLORS) {
        Some(pair) => Hybrid::PAIRS[pair] >> color & 1 != 0,
        None => kind % COLORS == color,
    }
}

/// The kinds of symbol that mana of another color could pay in their place: each color's, each
/// color's monocolored one, and each hybrid pair's.
const REPLACEABLE: usize = 2 * COLORS + Hybrid::PAIRS.len();

#[cfg(test)]
mod tests {
    use crate::{ManaColor, ManaCost, mana};

    fn with_blue(cost: &str) -> Vec<ManaCost> {
        mana(cost).ways_with_color_as_any(ManaColor::Blue).collect()
    }

    #[test]
    fn a_symbol_that_three_colors_pay_is_one_of_several_costs() {
        assert_eq!(with_blue("{1}{R}{C}"), [mana("{1}{U/R}{C}")]);
        assert_eq!(with_blue("{R/W}"), ["{R/W}", "{U}"].map(mana));
        assert_eq!(
            with_blue("{R/W}{R/W}{U/R}"),
            ["{R/W}{R/W}{U/R}", "{U}{R/W}{U/R}", "{U}{U}{U/R}"].map(mana)
        );
        assert_eq!(
            with_blue("{2/W}{2/U}"),
            ["{2/W}{2/U}", "{2/U}{2/U}"].map(mana)
        );
        assert_eq!(with_blue("{S}{R}"), ["{S}{R}", "{S}{U}"].map(mana));
        assert_eq!(with_blue("{S}{U}{C}"), [mana("{S}{U}{C}")]);
        assert_eq!(with_blue("{C/R}"), ["{C/R}", "{U}"].map(mana));
        assert_eq!(
            with_blue("{R}{C/R}"),
            ["{R}{C/R}", "{U}{C/R}", "{U}{U}"].map(mana)
        );
    }

    /// Symbols past the seven of one pair that a cost counts are ways apart too.
    #[test]
    fn the_first_cost_has_every_way_of_the_printed_one() {
        let many = ManaCost::new(0, [0, 0, 0, 9, 0, 0]);
        for cost in [many, mana("{R/W}{R/W}{B/G}"), mana("{2/R}{2/W}{G}")] {
            let ways: Vec<_> = cost.ways_with_color_as_any(ManaColor::Blue).collect();
            let again: Vec<_> = ways[0].ways_with_color_as_any(ManaColor::Blue).collect();
            assert_eq!(ways, again);
            assert!(ways.iter().all(|way| way.total(0) == cost.total(0)));
        }
        assert_eq!(many.ways_with_color_as_any(ManaColor::Blue).count(), 3);
        let colorless = mana("{R/W}").ways_with_color_as_any(ManaColor::Colorless);
        assert_eq!(colorless.collect::<Vec<_>>(), [mana("{R/W}")]);
    }

    /// White mana spent as red mana.
    #[test]
    fn one_color_as_another_pays_the_symbols_of_that_color() {
        let ways = |cost: &str| -> Vec<ManaCost> {
            mana(cost)
                .ways_with_color_as(ManaColor::White, crate::Colors::RED)
                .collect()
        };
        assert_eq!(ways("{1}{R}{R}{G}"), [mana("{1}{R/W}{R/W}{G}")]);
        assert_eq!(ways("{R/G}"), [mana("{R/G}"), mana("{W}")]);
        assert_eq!(ways("{2/R}"), [mana("{2/R}"), mana("{2/W}")]);
        for unchanged in ["{0}", "{W}", "{B/G}", "{2/G}", "{C}"] {
            assert_eq!(ways(unchanged), [mana(unchanged)], "{unchanged}");
        }
    }

    /// White mana spent as mana of each other color, one color at a time, is spent as mana of any color.
    #[test]
    fn one_color_as_every_other_is_that_color_as_any() {
        for cost in [
            "{1}{W}{U}{B}{R}{G}{C}",
            "{R/G}{R/G}",
            "{2/R}{2/W}",
            "{W/U}{B}",
        ] {
            let every: Vec<_> = mana(cost)
                .ways_with_color_as(ManaColor::White, crate::Colors::ALL)
                .collect();
            let any: Vec<_> = mana(cost)
                .ways_with_color_as_any(ManaColor::White)
                .collect();
            assert_eq!(every, any, "{cost}");
        }
    }
}
