//! Costs whose colored symbols colorless mana may pay, all of them or their colorless hybrid ones.

use super::{HybridCounts as _, ManaColor, ManaCost, SymbolCount};

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// This cost as a player pays it who "may spend colorless mana as though it were mana of any
    /// color" ([CR 609.4b]): "this affects only how the player may pay a cost. It doesn't change
    /// that cost, and it doesn't change what mana was actually spent to pay that cost." Mana of
    /// each color still pays only the symbols it could. A cost with no colored symbol is
    /// unchanged, since colorless mana pays the rest of it already.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    #[must_use]
    pub fn paid_with_colorless(mut self) -> ManaCost<N, S> {
        self.hybrid = self.hybrid.with_colorless(self.has_colored_symbols());
        self
    }

    /// Whether colorless mana may pay some of its colored symbols: all of them where a rule lets it
    /// ([`ManaCost::paid_with_colorless`]), or its colorless hybrid ones, such as {C/W}
    /// ([CR 107.4e]): "Each one represents a cost that can be paid in one of two ways, as
    /// represented by the two halves of the symbol."
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    #[inline]
    pub fn colorless_pays_colored(&self) -> bool {
        self.hybrid.takes_colorless() || self.hybrid.has_colorless_hybrid()
    }

    /// How many of its symbols of the color at `color` colorless mana may pay.
    pub fn colorless_payable(&self, color: usize) -> u64 {
        let symbols = self.symbols[color].into();
        if self.hybrid.takes_colorless() {
            symbols
        } else {
            // Mana of the color may have paid some of them already.
            symbols.min(self.hybrid.colorless_hybrid(color).into())
        }
    }

    /// The same once one colorless mana paid a symbol of the color at `color`, or `None` where it
    /// may pay none.
    #[must_use]
    pub fn paying_half_with_colorless(mut self, color: usize) -> Option<ManaCost<N, S>> {
        if self.colorless_payable(color) == 0 {
            return None;
        }
        if self.hybrid.has_colorless_hybrid() {
            let mut counts = std::array::from_fn(|color| self.hybrid.colorless_hybrid(color));
            counts[color] = counts[color].saturating_sub(1);
            self.hybrid = self.hybrid.with_colorless_hybrid(counts);
        }
        self.symbols[color] -= S::from(1);
        Some(self)
    }

    /// The same with its colorless hybrid symbols as ordinary symbols of their colors.
    #[must_use]
    pub fn paid_with_colored_halves(mut self) -> ManaCost<N, S> {
        self.hybrid = self.hybrid.with_colorless_hybrid([0; 5]);
        self
    }

    /// The same, with colored symbols that only colored mana pays.
    #[must_use]
    pub fn paid_with_own_colors(mut self) -> ManaCost<N, S> {
        self.hybrid = self.hybrid.with_colorless(false);
        self
    }

    /// Whether it has a symbol that asks for a color: a colored, a Phyrexian (which is one
    /// of its color's) or a hybrid one.
    pub fn has_colored_symbols(&self) -> bool {
        self.symbols[..ManaColor::Colorless as usize]
            .iter()
            .any(|&n| n != S::NO_SYMBOLS)
            || self.hybrid.has_pairs()
            || self.hybrid.has_monocolored()
    }

    /// Whether one of its symbols can be paid with mana that its count of symbols by kind does
    /// not say: a monocolored hybrid symbol with two mana of any type, a colorless hybrid one, or any
    /// colored symbol where the cost says so, with colorless mana, or a {C} symbol with colored mana
    /// where the cost says that. A payment then tries each of the plain costs that the cost can be
    /// paid as.
    #[inline]
    pub fn has_other_ways(&self) -> bool {
        self.colorless_pays_colored()
            || self.hybrid.has_monocolored()
            || self.hybrid.only_color().is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::{ManaCost, mana};

    /// Ulalek's cost.
    const ULALEK: ManaCost = mana("{C/W}{C/U}{C/B}{C/R}{C/G}");

    #[test]
    fn a_colorless_hybrid_symbol_is_a_symbol_of_its_color() {
        assert_eq!(ULALEK.symbols, [1, 1, 1, 1, 1, 0]);
        assert_eq!((ULALEK.mana_value(), ULALEK.total(0)), (5, 5));
        assert_eq!(ULALEK.color_bits(), 0b11111);
        assert_eq!((ULALEK.phyrexian(), ULALEK.snow()), (0, 0));
        assert!(!ULALEK.hybrid.has_pairs() && !ULALEK.hybrid.has_monocolored());
        assert!(ULALEK.has_other_ways() && !ULALEK.hybrid.takes_colorless());
        assert_ne!(ULALEK, mana("{W}{U}{B}{R}{G}"));
        assert_eq!(ULALEK.paid_with_colored_halves(), mana("{W}{U}{B}{R}{G}"));
        assert_eq!(ULALEK.paying_life(0), ULALEK);
        assert_eq!(ULALEK.as_any_color(), mana("{5}"));
        assert!(format!("{:?}", mana("{C/W}{C/W}")).contains("Hybrid { C/W: 2 }"));
    }

    #[test]
    fn colorless_mana_pays_only_the_colorless_hybrid_symbols() {
        let cost = mana("{1}{W}{C/W}{U}");
        assert_eq!([0, 1].map(|color| cost.colorless_payable(color)), [1, 0]);
        assert_eq!(cost.paying_half_with_colorless(0), Some(mana("{1}{W}{U}")));
        assert_eq!(cost.paying_half_with_colorless(1), None);
        // White mana pays the {W}, and the symbol left still takes either.
        let mut left = cost;
        left.symbols[0] -= 1;
        assert_eq!(left.colorless_payable(0), 1);
        left.symbols[0] -= 1;
        assert_eq!(left.colorless_payable(0), 0);
        let any = ULALEK.paid_with_colorless();
        assert_eq!(any, mana("{W}{U}{B}{R}{G}").paid_with_colorless());
    }

    #[test]
    fn colorless_hybrid_symbols_add_up_and_fit_a_wide_payment() {
        let two = ULALEK.plus(mana("{2}{W}{C/W}"));
        assert_eq!(two, mana("{2}{W}{C/W}{C/W}{C/U}{C/B}{C/R}{C/G}"));
        assert_eq!(mana("{C/W}").plus(mana("{3}{G}")), mana("{3}{G}{C/W}"));
        // Beside another kind, they are symbols of their color.
        assert_eq!(mana("{C/W}").plus(mana("{B/R}")), mana("{W}{B/R}"));
        assert_eq!(mana("{S}").plus(mana("{C/W}")), mana("{W}{S}"));
        for cost in [ULALEK, two] {
            let wide = cost.try_map_symbols::<u64>().expect("more room");
            assert_eq!(wide.total(0), cost.total(0));
            assert_eq!(wide.prompt_cost(), cost);
            assert_eq!(wide.try_map_symbols::<u8>(), Some(cost));
        }
    }

    #[test]
    fn only_a_cost_with_a_colored_symbol_takes_colorless_mana_for_one() {
        for cost in ["{W}", "{1}{W/B}", "{2/W}", "{C}{B/P}"] {
            assert!(mana(cost).paid_with_colorless().has_other_ways(), "{cost}");
        }
        for cost in ["{3}", "{C}{C}", "{0}"] {
            assert_eq!(mana(cost).paid_with_colorless(), mana(cost));
        }
        assert!(!mana("{W}").has_other_ways() && mana("{2/W}").has_other_ways());
        let paid = mana("{1}{W}").paid_with_colorless();
        assert_ne!(paid, mana("{1}{W}"));
        assert_eq!((paid.mana_value(), paid.total(0)), (2, 2));
        assert!(format!("{paid:?}").contains("colorless_pays_colored"));
    }

    /// The two printed kinds of hybrid symbol keep their counts beside the flag, and taking
    /// symbols away keeps the flag.
    #[test]
    fn the_flag_is_kept_beside_the_hybrid_symbols() {
        let pairs = mana("{W/B}{W/B}{G/U}").paid_with_colorless();
        assert_eq!(pairs.hybrid.pairs().count(), 2);
        assert_eq!((pairs.total(0), pairs.phyrexian()), (3, 0));
        let fewer = pairs.hybrid.without_one(0b10_010);
        assert!(fewer.takes_colorless() && fewer.count(5) == 2);
        assert_eq!(pairs.paid_with_own_colors(), mana("{W/B}{W/B}{G/U}"));

        let twos = mana("{2/W}{2/W}{2/B}").paid_with_colorless();
        assert_eq!(
            twos.hybrid.monocolored(),
            mana("{2/W}{2/W}{2/B}").hybrid.monocolored()
        );
        assert_eq!((twos.phyrexian(), twos.total(0)), (0, 3));
        assert!(!twos.hybrid.has_pairs());
        let none = twos.hybrid.with_monocolored(crate::Monocolored::NONE);
        assert!(none.takes_colorless() && !none.has_monocolored());
        assert_eq!(twos.paid_with_own_colors(), mana("{2/W}{2/W}{2/B}"));

        // The Phyrexian symbols of a cost that colorless mana pays are settled.
        let settled = mana("{B/P}").paying_life(0).paid_with_colorless();
        assert_eq!(settled.paying_life(0), settled);
        let wide = settled.try_map_symbols::<u64>().expect("more room");
        assert!(wide.colorless_pays_colored());
        assert_eq!(wide.try_map_symbols::<u8>(), Some(settled));
    }
}
