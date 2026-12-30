//! Costs of a player who may spend mana of one color as though it were mana of any color, and other
//! mana only as though it were colorless mana.

use super::{HybridCounts as _, ManaColor, ManaCost, SymbolCount};

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// This cost as a player pays it who "may spend white mana as though it were mana of any color"
    /// and "may spend other mana only as though it were colorless mana" ([CR 609.4b]): "this affects
    /// only how the player may pay a cost. It doesn't change that cost, and it doesn't change what
    /// mana was actually spent to pay that cost." So only mana of `color` pays a colored or hybrid
    /// symbol, whichever color that names, and each becomes a symbol of `color`. Any other mana pays
    /// the {C} symbols, which mana of `color` doesn't ([`super::Hybrid::only_color`]), and all mana
    /// pays the generic part. Mana of `color` pays the colored half of a symbol such as {C/U} and
    /// any other mana its colorless half, so each of those is one generic mana.
    ///
    /// A cost with more colored symbols than its numbers hold stays as it is.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    #[must_use]
    pub fn paid_only_as(mut self, color: ManaColor) -> Self
    where
        N: From<u8> + std::ops::AddAssign,
    {
        const COLORLESS: usize = ManaColor::Colorless as usize;
        let own = color as usize;
        if own < COLORLESS && self.hybrid.has_colorless_hybrid() {
            for color in 0..COLORLESS {
                let halves = u8::try_from(self.colorless_payable(color)).unwrap_or(u8::MAX);
                self.symbols[color] -= S::from(halves);
                self.generic += N::from(halves);
            }
            self.hybrid = self.hybrid.with_colorless_hybrid([0; 5]);
        }
        let (phyrexian, monocolored) = (self.phyrexian(), self.hybrid.monocolored());
        let pairs = self.hybrid.pairs().map(|(_, n)| n);
        let colored = (self.symbols[..COLORLESS].iter().map(|&n| n.into()))
            .chain(pairs)
            .fold(0, u64::saturating_add);
        let Some(colored) = S::try_from(colored).ok().filter(|_| own < COLORLESS) else {
            return self;
        };
        self.symbols[..COLORLESS].fill(S::NO_SYMBOLS);
        self.symbols[own] = colored;
        let snow = self.hybrid.snow();
        self.hybrid = if !monocolored.is_empty() {
            S::Hybrid::default().with_monocolored(monocolored.all_of(own))
        } else if snow > 0 {
            S::Hybrid::default().with_snow(snow)
        } else {
            // The Phyrexian symbols are now of the one color among the symbols.
            S::Hybrid::default().with_phyrexian(phyrexian)
        };
        if self.symbols[COLORLESS] != S::NO_SYMBOLS && self.hybrid.is_empty() {
            self.hybrid = self.hybrid.with_only_color(u8::try_from(own).ok());
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::{ManaColor, ManaCost, mana};

    fn with_white(cost: &str) -> ManaCost {
        mana(cost).paid_only_as(ManaColor::White)
    }

    #[test]
    fn every_colored_symbol_asks_for_the_one_color() {
        for (cost, paid) in [
            ("{3}", "{3}"),
            ("{1}{B}{G}", "{1}{W}{W}"),
            ("{W}{U/R}", "{W}{W}"),
            ("{2/B}{2/G}", "{2/W}{2/W}"),
            ("{S}{G}", "{S}{W}"),
            ("{1}{B}{C/U}{C/W}", "{3}{W}"),
        ] {
            assert_eq!(with_white(cost), mana(paid), "{cost}");
        }
        let phyrexian = with_white("{1}{G/P}");
        assert_eq!((phyrexian.phyrexian(), phyrexian.symbols[0]), (1, 1));
        assert_eq!(phyrexian.paying_life(1), mana("{1}"));
        assert_eq!(with_white("{R/G/P}").paying_life(1), mana("{0}"));
    }

    #[test]
    fn a_colorless_symbol_says_which_color_does_not_pay_it() {
        let cost = with_white("{2}{C}{G}");
        assert_eq!(cost.hybrid.only_color(), Some(0));
        assert!(cost.has_other_ways());
        assert_eq!((cost.total(0), cost.phyrexian(), cost.snow()), (4, 0, 0));
        assert!(!cost.hybrid.has_pairs() && !cost.hybrid.has_monocolored());
        assert_eq!(cost.paid_only_as(ManaColor::White), cost);
        assert!(format!("{cost:?}").contains("only_color"));
        let wide = cost.try_map_symbols::<u64>().expect("more room");
        assert_eq!(wide.try_map_symbols::<u8>(), Some(cost));
    }
}
