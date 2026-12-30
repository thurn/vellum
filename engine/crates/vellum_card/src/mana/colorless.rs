//! Costs whose colored symbols colorless mana may pay.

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

    /// Whether colorless mana may pay its colored symbols ([`ManaCost::paid_with_colorless`]).
    #[inline]
    pub fn colorless_pays_colored(&self) -> bool {
        self.hybrid.takes_colorless()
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
    /// not say: a monocolored hybrid symbol with two mana of any type, or, where the cost says
    /// so, a colored symbol with colorless mana or a {C} symbol with colored mana. A payment then tries each of the plain costs
    /// that the cost can be paid as.
    #[inline]
    pub fn has_other_ways(&self) -> bool {
        self.colorless_pays_colored()
            || self.hybrid.has_monocolored()
            || self.hybrid.only_color().is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;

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
