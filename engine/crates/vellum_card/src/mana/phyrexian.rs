//! The color of a cost's Phyrexian symbols as costs are added and reduced.
//!
//! [CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f): "A Phyrexian mana symbol
//! represents a cost that can be paid either with one mana of its color or by paying 2 life."

use super::{Hybrid, HybridCounts as _, ManaCost, SymbolCount};
use crate::mana_notation::has_another_color;

impl<N> ManaCost<N> {
    /// The hybrid symbols of this cost and `other` together, with the color of their Phyrexian
    /// symbols, and the generic mana of those it can't hold beside the others ([`Hybrid::plus`]).
    #[must_use]
    pub const fn hybrid_plus(&self, other: &ManaCost<N>) -> (Hybrid, u8) {
        let (sum, generic) = self.hybrid.plus(other.hybrid);
        if sum.phyrexian() == 0 || sum.phyrexian_pair().is_some() {
            return (sum, generic);
        }
        (self.phyrexian_plus(other, sum), generic)
    }

    /// `sum`, the Phyrexian symbols of this cost and `other`, with their color. A cost holds
    /// Phyrexian symbols of one color, so where the two costs' differ, those of `other` are
    /// ordinary symbols of their color. No printed spell adds two such costs together.
    #[cold]
    #[inline(never)]
    const fn phyrexian_plus(&self, other: &ManaCost<N>, sum: Hybrid) -> Hybrid {
        let (color, n) = match (self.color_of_phyrexian(), other.color_of_phyrexian()) {
            (Some(mine), Some(theirs)) if mine != theirs => (mine, self.hybrid.phyrexian()),
            (Some(color), _) | (None, Some(color)) => (color, sum.phyrexian()),
            (None, None) => return sum,
        };
        let at = color as usize;
        let named = has_another_color(self.symbols, at) || has_another_color(other.symbols, at);
        sum.with_phyrexian(n)
            .naming_phyrexian_color(if named { Some(color) } else { None })
    }

    /// [`ManaCost::phyrexian_color`] of a cost in a constant.
    const fn color_of_phyrexian(&self) -> Option<u8> {
        if self.hybrid.phyrexian() == 0 || self.hybrid.phyrexian_pair().is_some() {
            return None;
        }
        if let Some(named) = self.hybrid.named_phyrexian_color() {
            return Some(named);
        }
        let [color, ..] = self.color_bits().trailing_zeros().to_le_bytes();
        if color < 5 { Some(color) } else { None }
    }
}

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// This cost once some of its symbols are gone, where its Phyrexian symbols are of `color`
    /// ([`ManaCost::phyrexian_color`] before): it has no more of them than symbols of that color,
    /// since a Phyrexian symbol is one of its color's.
    #[must_use]
    pub fn with_phyrexian_among(mut self, color: Option<usize>) -> ManaCost<N, S> {
        if let Some(color) = color {
            let left: u64 = self.symbols[color].into();
            let kept = u64::from(self.phyrexian()).min(left);
            self.hybrid = (self.hybrid).with_phyrexian(u8::try_from(kept).unwrap_or(u8::MAX));
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ManaColor, ManaCost, mana};

    const BLACK: Option<usize> = Some(ManaColor::Black.index());

    /// The cost of Omnath, Locus of All, whose one Phyrexian symbol is black among all five
    /// colors.
    const OMNATH: ManaCost = mana("{W}{U}{B/P}{R}{G}");

    #[test]
    fn only_the_symbols_of_the_phyrexian_color_are_paid_with_life() {
        assert_eq!((OMNATH.phyrexian(), OMNATH.phyrexian_color()), (1, BLACK));
        assert_eq!((OMNATH.mana_value(), OMNATH.color_bits()), (5, 0b11111));
        assert_eq!(OMNATH.paying_life(0), mana("{W}{U}{B}{R}{G}"));
        assert_eq!(OMNATH.paying_life(1), mana("{W}{U}{R}{G}"));
        assert_eq!(mana("{1}{G}{U/P}").paying_life(1), mana("{1}{G}"));
        // A rule that lets life pay for one color leaves the Phyrexian symbols of another.
        assert_eq!(
            OMNATH.paying_life_of(ManaColor::White, 1),
            mana("{U}{B/P}{R}{G}")
        );
        assert_eq!(
            OMNATH.paying_life_of(ManaColor::Black, 1),
            mana("{W}{U}{R}{G}")
        );
    }

    #[test]
    fn the_wide_payment_keeps_the_color() {
        for cost in [OMNATH, mana("{2}{W}{G/P}{G/P}{G/P}"), mana("{B/P}{B/P}")] {
            let wide = cost.try_map_symbols::<u64>().unwrap();
            assert_eq!(wide.prompt_cost(), cost);
            assert_eq!(
                (wide.phyrexian(), wide.phyrexian_color()),
                (cost.phyrexian(), cost.phyrexian_color())
            );
            for life in 0..=3 {
                let paid = wide.paying_life(life);
                assert_eq!(paid.prompt_cost(), cost.paying_life(life));
                assert_eq!(paid.phyrexian(), 0);
            }
        }
    }

    #[test]
    fn adding_symbols_of_another_color_keeps_the_color() {
        let probe = mana("{B/P}");
        for (sum, read) in [
            (probe.plus(mana("{W}{R}")), "{W}{R}{B/P}"),
            (mana("{W}{R}").plus(probe), "{W}{R}{B/P}"),
            (probe.plus(mana("{1}{B}")), "{1}{B}{B/P}"),
            (OMNATH.plus(mana("{2}{B/P}")), "{2}{W}{U}{B/P}{B/P}{R}{G}"),
            (mana("{2}{B/P}").plus(OMNATH), "{2}{W}{U}{B/P}{B/P}{R}{G}"),
            // Those of a second color are ordinary symbols.
            (probe.plus(mana("{W/P}")), "{W}{B/P}"),
        ] {
            assert_eq!(sum, mana(read), "{read}");
        }
    }

    #[test]
    fn reducing_a_cost_takes_a_phyrexian_symbol_with_its_color_alone() {
        let less = |by| OMNATH.reduced_by(&mana(by));
        assert_eq!(less("{W}"), mana("{U}{B/P}{R}{G}"));
        assert_eq!(less("{B}"), mana("{W}{U}{R}{G}"));
        assert_eq!(less("{2/B}"), mana("{W}{U}{R}{G}"));
        // The word may still name the color once no other is left.
        let left = less("{W}{U}{R}{G}");
        assert_eq!((left.phyrexian(), left.phyrexian_color()), (1, BLACK));
        assert!(left.paying_life(1).is_zero());
    }
}
