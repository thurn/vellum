//! Monocolored hybrid symbols, such as {2/W}, and the costs without hybrid symbols that they
//! can be paid as.

/// The monocolored hybrid symbols of a cost ([CR 107.4e]): "a monocolored hybrid symbol such as
/// {2/B} can be paid with either one black mana or two mana of any type".
///
/// A player chooses the half of each symbol before the total cost is found ([CR 601.2b]): "If a
/// cost that will be paid as the spell is being cast includes hybrid mana symbols, the player
/// announces the nonhybrid equivalent cost they intend to pay." Vellum asks nothing, so the
/// choice stays open until the mana is paid, and what a change of the cost does to each choice
/// is kept here:
///
/// - `discount` is the generic mana already taken off the symbols that are paid as {2}, by a
///   reduction or by paying it. "Spells cost {1} less" leaves {2/W}{2/W}{2/W} payable with
///   {W}{W}{1}, {W}{3} or {5}.
/// - `least` is the least mana that a minimum, as Trinisphere's, leaves to pay for these
///   symbols, whichever halves are chosen.
///
/// Choices that leave more of the discount unused than another choice are never the cheapest
/// to pay, and [`Monocolored::ways`] skips them.
///
/// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Monocolored {
    /// Symbols by color, in the order W, U, B, R, G: {2/W}, {2/U}, {2/B}, {2/R}, {2/G}.
    counts: [u8; 5],
    /// Below twice the number of symbols, as [`Monocolored::settled`] keeps it.
    discount: u8,
    /// 0 where every choice costs at least as much anyway.
    least: u8,
}

/// The bits of one color's count, the discount and the least mana, from the lowest: the thirty
/// bits [`super::Hybrid`] leaves for them.
const COUNT_BITS: usize = 3;
const DISCOUNT_SHIFT: usize = 5 * COUNT_BITS;
const DISCOUNT_BITS: usize = 7;
const LEAST_SHIFT: usize = DISCOUNT_SHIFT + DISCOUNT_BITS;

impl Monocolored {
    pub const NONE: Monocolored = Monocolored {
        counts: [0; 5],
        discount: 0,
        least: 0,
    };

    /// The most symbols of one color it counts.
    pub const MOST: u8 = crate::mana_notation::MOST_MONOCOLORED;

    /// These symbols of each color, W, U, B, R, G, at most [`Monocolored::MOST`] of each.
    pub const fn new(counts: [u8; 5]) -> Monocolored {
        let mut symbols = Monocolored::NONE;
        let mut c = 0;
        while c < 5 {
            symbols.counts[c] = if counts[c] > Monocolored::MOST {
                Monocolored::MOST
            } else {
                counts[c]
            };
            c += 1;
        }
        symbols
    }

    pub(super) const fn of_bits(bits: u32) -> Monocolored {
        let mut symbols = Monocolored::NONE;
        let mut c = 0;
        while c < 5 {
            symbols.counts[c] = ((bits >> (COUNT_BITS * c)) & 0b111) as u8;
            c += 1;
        }
        symbols.discount = ((bits >> DISCOUNT_SHIFT) & ((1 << DISCOUNT_BITS) - 1)) as u8;
        symbols.least = ((bits >> LEAST_SHIFT) & 0xFF) as u8;
        symbols
    }

    pub(super) const fn bits(self) -> u32 {
        let mut bits =
            ((self.discount as u32) << DISCOUNT_SHIFT) | ((self.least as u32) << LEAST_SHIFT);
        let mut c = 0;
        while c < 5 {
            bits |= (self.counts[c] as u32) << (COUNT_BITS * c);
            c += 1;
        }
        bits
    }

    /// As many symbols, each of the color at `color`, at most [`Monocolored::MOST`].
    #[must_use]
    pub const fn all_of(self, color: usize) -> Monocolored {
        let symbols = self.symbols();
        let mut all = Monocolored {
            counts: [0; 5],
            ..self
        };
        all.counts[color] = if symbols > Monocolored::MOST {
            Monocolored::MOST
        } else {
            symbols
        };
        all
    }

    pub const fn is_empty(self) -> bool {
        self.symbols() == 0
    }

    /// How many symbols of the color at `color` it has.
    pub const fn count(self, color: usize) -> u8 {
        self.counts[color]
    }

    /// How many symbols it has.
    pub const fn symbols(self) -> u8 {
        let mut n = 0;
        let mut c = 0;
        while c < 5 {
            n += self.counts[c];
            c += 1;
        }
        n
    }

    /// The colors of its symbols, a bit per color ([CR 202.2d]): "An object with one or more
    /// hybrid mana symbols ... in its mana cost is all of the colors of those mana symbols".
    ///
    /// [CR 202.2d]: https://yawgatog.com/resources/magic-rules/#R2022d
    pub const fn colors(self) -> u8 {
        let mut bits = 0;
        let mut c = 0;
        while c < 5 {
            if self.counts[c] > 0 {
                bits |= 1 << c;
            }
            c += 1;
        }
        bits
    }

    /// The least mana that pays them: one mana for each symbol, less one symbol for each {2} of
    /// the discount, and never below the minimum.
    pub const fn least_mana(self) -> u8 {
        let mana = self.symbols().saturating_sub(self.discount / 2);
        if mana > self.least { mana } else { self.least }
    }

    /// The generic mana that pays them when each is paid as {2}.
    pub const fn as_generic(self) -> u8 {
        let mana = (2 * self.symbols()).saturating_sub(self.discount);
        if mana > self.least { mana } else { self.least }
    }

    /// Both costs' symbols, with the generic mana of those past [`Monocolored::MOST`].
    #[must_use]
    pub const fn plus(self, other: Monocolored) -> (Monocolored, u8) {
        let mut counts = self.counts;
        let mut generic = 0;
        let mut c = 0;
        while c < 5 {
            counts[c] += other.counts[c];
            if counts[c] > Monocolored::MOST {
                generic += 2 * (counts[c] - Monocolored::MOST);
                counts[c] = Monocolored::MOST;
            }
            c += 1;
        }
        let sum = Monocolored {
            counts,
            discount: self.discount + other.discount,
            least: self.least.saturating_add(other.least),
        };
        (sum, generic)
    }

    /// These symbols where some are left to choose between, or none and the generic mana they
    /// have come to.
    const fn settled(self) -> (Monocolored, u8) {
        if self.discount >= 2 * self.symbols() {
            (Monocolored::NONE, self.least)
        } else {
            (self, 0)
        }
    }

    /// What is left once `mana` generic mana is taken off by a reduction ([CR 118.7a]):
    /// "Effects that reduce a cost by an amount of generic mana affect only the generic mana
    /// component of that cost." Only a symbol paid as {2} has a generic component.
    ///
    /// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
    #[must_use]
    pub fn reduced(self, mana: u64) -> (Monocolored, u8) {
        let most = u64::from(2 * self.symbols());
        let discount = u64::from(self.discount).saturating_add(mana).min(most);
        Monocolored {
            discount: u8::try_from(discount).unwrap_or(u8::MAX),
            ..self
        }
        .settled()
    }

    /// The same once `mana` generic mana is added to the cost, and how much of it the symbols
    /// don't take: it comes before every reduction ([CR 601.2f]), so it first makes up for the
    /// discount.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    #[must_use]
    pub fn raised(self, mana: u64) -> (Monocolored, u64) {
        let made_up = u8::try_from(mana).map_or(self.discount, |mana| self.discount.min(mana));
        let raised = Monocolored {
            discount: self.discount - made_up,
            ..self
        };
        (raised, mana - u64::from(made_up))
    }

    /// The same where they cost at least `mana` whichever halves are chosen.
    #[must_use]
    pub fn at_least(self, mana: u64) -> Monocolored {
        let least = u8::try_from(mana).unwrap_or(u8::MAX);
        let without = Monocolored { least: 0, ..self };
        if least > without.least_mana() {
            Monocolored { least, ..self }
        } else {
            without
        }
    }

    /// What is left once `mana` generic mana is paid toward them, and the generic mana that
    /// leaves.
    #[must_use]
    pub fn paying_generic(self, mana: u64) -> (Monocolored, u8) {
        let paid = u8::try_from(mana).unwrap_or(u8::MAX);
        let (left, generic) = self.reduced(mana);
        if left.is_empty() {
            return (left, generic.saturating_sub(paid));
        }
        (left.at_least(self.least.saturating_sub(paid).into()), 0)
    }

    /// What is left once one mana of the color at `color` pays one symbol of it, and the generic
    /// mana that leaves. `None` with no symbol of the color.
    #[must_use]
    pub fn paying_color(self, color: usize) -> Option<(Monocolored, u8)> {
        let mut left = self;
        left.counts[color] = left.counts.get(color)?.checked_sub(1)?;
        left.least = left.least.saturating_sub(1);
        let (left, generic) = left.settled();
        Some((left.at_least(left.least.into()), generic))
    }

    /// Takes away one symbol of the color at `color`, as a reduction by one mana of the color
    /// does to a symbol whose colored half is chosen ([CR 118.7c]).
    ///
    /// [CR 118.7c]: https://yawgatog.com/resources/magic-rules/#R1187c
    #[must_use]
    pub fn without_one(self, color: usize) -> Option<(Monocolored, u8)> {
        let mut left = self;
        left.counts[color] = left.counts.get(color)?.checked_sub(1)?;
        Some(left.settled())
    }

    /// These with `n` symbols of the color at `from` of the color at `to` instead. `None` where that
    /// is more than it counts.
    pub(super) fn recolored(mut self, from: usize, to: usize, n: u8) -> Option<Monocolored> {
        self.counts[from] = self.counts[from].checked_sub(n)?;
        self.counts[to] += n;
        (self.counts[to] <= Monocolored::MOST).then_some(self)
    }

    /// The costs without hybrid symbols that these can be paid as: how many of each color's
    /// symbols are paid with their color, and the generic mana that pays the rest. The one with
    /// the most colored mana comes first, and the last pays every symbol as {2}.
    ///
    /// Three symbols of different colors have eight, the most that a printed cost of three
    /// symbols has.
    pub fn ways(self) -> impl Iterator<Item = ([u8; 5], u8)> {
        let symbols = self.symbols();
        let fewest = self.discount.div_ceil(2);
        // Each number below this names one choice, a digit for each color.
        let choices = (self.counts.iter()).fold(1u32, |all, &n| all * (u32::from(n) + 1));
        (fewest..=symbols).flat_map(move |as_generic| {
            (0..choices).filter_map(move |mut choice| {
                let mut colored = [0u8; 5];
                for (paid, &n) in colored.iter_mut().zip(&self.counts) {
                    let digits = u32::from(n) + 1;
                    *paid = n - u8::try_from(choice % digits).expect("at most seven symbols");
                    choice /= digits;
                }
                let of_color: u8 = colored.iter().sum();
                (of_color + as_generic == symbols).then(|| {
                    let generic =
                        (2 * as_generic - self.discount).max(self.least.saturating_sub(of_color));
                    (colored, generic)
                })
            })
        })
    }

    /// The symbols and the generic mana that write what is left to pay: the last symbols give
    /// way to the discount, two generic mana for each. For symbols of one color this cost has
    /// the same ways to be paid.
    pub fn as_written(self) -> ([u8; 5], u8) {
        let mut written = self.counts;
        for _ in 0..self.discount.div_ceil(2) {
            if let Some(last) = written.iter_mut().rev().find(|n| **n > 0) {
                *last -= 1;
            }
        }
        let left: u8 = written.iter().sum();
        let generic = (self.discount % 2).max(self.least_mana().saturating_sub(left));
        (written, generic)
    }

    /// Writes each symbol with its count, for [`super::Hybrid`]'s `Debug`.
    pub(super) fn write_debug(self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let colors = ["W", "U", "B", "R", "G"].iter().zip(self.counts);
        let mut sep = " ";
        for (letter, n) in colors.filter(|&(_, n)| n > 0) {
            write!(f, "{sep}2/{letter}: {n}")?;
            sep = ", ";
        }
        for (what, n) in [("discount", self.discount), ("least", self.least)] {
            if n > 0 {
                write!(f, "{sep}{what}: {n}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Monocolored;

    /// {2/R}{2/W}{2/B}, Defibrillating Current's cost.
    const THREE_COLORS: Monocolored = Monocolored::new([1, 0, 1, 1, 0]);
    /// {2/W}{2/W}{2/W}, Spectral Procession's cost.
    const THREE_WHITE: Monocolored = Monocolored::new([3, 0, 0, 0, 0]);

    fn white_ways(symbols: Monocolored) -> Vec<(u8, u8)> {
        symbols.ways().map(|(c, generic)| (c[0], generic)).collect()
    }

    #[test]
    fn three_symbols_have_eight_ways_from_the_most_colored() {
        let ways: Vec<_> = THREE_COLORS.ways().collect();
        assert_eq!(ways.len(), 8);
        assert_eq!(ways[0], ([1, 0, 1, 1, 0], 0));
        assert_eq!(ways[7], ([0; 5], 6));
        assert!(ways.windows(2).all(|w| w[0].1 <= w[1].1));
        assert_eq!(white_ways(THREE_WHITE), [(3, 0), (2, 2), (1, 4), (0, 6)]);
    }

    #[test]
    fn a_reduction_takes_only_from_symbols_paid_as_two() {
        let (one_less, _) = THREE_WHITE.reduced(1);
        assert_eq!(white_ways(one_less), [(2, 1), (1, 3), (0, 5)]);
        assert_eq!((one_less.least_mana(), one_less.as_generic()), (3, 5));
        let (two_less, _) = THREE_WHITE.reduced(2);
        assert_eq!(white_ways(two_less), [(2, 0), (1, 2), (0, 4)]);
        assert_eq!(THREE_WHITE.reduced(9), (Monocolored::NONE, 0));
        assert_eq!(two_less.raised(1), (one_less, 0));
        assert_eq!(two_less.raised(5), (THREE_WHITE, 3));
    }

    #[test]
    fn a_minimum_counts_whichever_half_is_paid() {
        let four = THREE_WHITE.at_least(4);
        assert_eq!(white_ways(four), [(3, 1), (2, 2), (1, 4), (0, 6)]);
        assert_eq!(THREE_WHITE.at_least(3), THREE_WHITE);
        // A minimum of three on a cost that two less mana would pay.
        let least = THREE_WHITE.reduced(2).0.at_least(3);
        assert_eq!(white_ways(least), [(2, 1), (1, 2), (0, 4)]);
    }

    #[test]
    fn paying_a_unit_leaves_the_rest_of_the_cost() {
        let (after_white, _) = THREE_WHITE.paying_color(0).expect("a white symbol");
        assert_eq!(white_ways(after_white), [(2, 0), (1, 2), (0, 4)]);
        assert_eq!(THREE_WHITE.paying_color(1), None);
        assert_eq!(THREE_WHITE.paying_color(5), None);
        let (after_any, _) = THREE_WHITE.paying_generic(1);
        assert_eq!(white_ways(after_any), [(2, 1), (1, 3), (0, 5)]);
        // The last symbol, half paid with one mana of another color, takes any other.
        let half = THREE_WHITE.paying_generic(5).0;
        assert_eq!(white_ways(half), [(0, 1)]);
        assert_eq!(half.paying_generic(1), (Monocolored::NONE, 0));
        // A minimum of three on one symbol: two units pay toward it, and one of any type is left.
        let one = Monocolored::new([1, 0, 0, 0, 0]).at_least(3);
        assert_eq!(one.paying_color(0), Some((Monocolored::NONE, 2)));
        assert_eq!(one.paying_generic(2), (Monocolored::NONE, 1));
    }

    #[test]
    fn the_bits_hold_every_part() {
        let symbols = Monocolored::new([7, 0, 3, 0, 7])
            .reduced(33)
            .0
            .at_least(200);
        assert_eq!(Monocolored::of_bits(symbols.bits()), symbols);
        assert!(symbols.bits() < 1 << 30);
    }
}
