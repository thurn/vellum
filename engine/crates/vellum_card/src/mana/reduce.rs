//! A cost reduced by another cost's mana, as power-up's is by its permanent's mana cost.

use super::{Hybrid, HybridCounts as _, ManaCost, SymbolCount};

impl ManaCost {
    /// This cost reduced by the mana of `by`, as a power-up ability's cost is by its
    /// permanent's mana cost ([CR 702.193b]): "Generic mana in the permanent's mana cost
    /// reduces generic mana in the cost to activate its power-up ability. Colored and
    /// colorless mana in the permanent's mana cost reduces mana of the same type, and any
    /// excess reduces that much generic mana." A symbol the cost has none of reduces generic
    /// mana ([CR 118.7b]): "If a cost is reduced by an amount of colored or colorless mana, but
    /// the cost doesn't require mana of that type, the cost is reduced by that amount of
    /// generic mana." A hybrid symbol of `by` reduces a symbol of its own pair, else one of
    /// either color, else one generic mana: the half the payer would choose ([CR 118.7e]). A
    /// monocolored one, such as {2/W}, reduces two generic mana where that many are left, else a
    /// symbol of its color. A monocolored symbol of this cost is reduced by its color, and by
    /// generic mana as [`super::Monocolored::reduced`] says.
    /// An {S} of `by` reduces one generic mana ([CR 118.7g]): "If a cost is reduced by an amount of
    /// mana represented by one or more snow mana symbols, the cost is reduced by that much generic
    /// mana."
    /// Nothing goes below zero, and `by`'s X counts as nothing. The X of this cost stays.
    ///
    /// [CR 702.193b]: https://yawgatog.com/resources/magic-rules/#R702193b
    /// [CR 118.7b]: https://yawgatog.com/resources/magic-rules/#R1187b
    /// [CR 118.7e]: https://yawgatog.com/resources/magic-rules/#R1187e
    /// [CR 118.7g]: https://yawgatog.com/resources/magic-rules/#R1187g
    #[must_use]
    pub fn reduced_by(self, by: &ManaCost) -> ManaCost {
        let mut cost = self;
        let phyrexian = self.phyrexian_color();
        // Snow mana reduces generic mana (CR 118.7g), and nothing reduces this cost's own {S}.
        let mut excess = u32::from(by.generic) + u32::from(by.snow());
        for (have, &less) in cost.symbols.iter_mut().zip(&by.symbols) {
            let taken = (*have).min(less);
            *have -= taken;
            excess += u32::from(less - taken);
        }
        for (pair, n) in by.hybrid.pairs() {
            for _ in 0..n {
                if Hybrid::pair(pair).is_some_and(|i| cost.hybrid.count(i) > 0) {
                    cost.hybrid = cost.hybrid.without_one(pair);
                } else if let Some(color) =
                    (0..5).find(|&c| pair & (1 << c) != 0 && cost.symbols[c] > 0)
                {
                    cost.symbols[color] -= 1;
                } else {
                    excess += 1;
                }
            }
        }
        if by.hybrid.has_monocolored() || cost.hybrid.has_monocolored() {
            return (cost.reduced_by_monocolored(by, excess)).with_phyrexian_among(phyrexian);
        }
        cost.generic = u8::try_from(u32::from(cost.generic).saturating_sub(excess)).unwrap_or(0);
        cost.with_phyrexian_among(phyrexian)
    }

    /// This mana, which reduces `cost`, as plain symbols and generic mana: each {S} as one generic
    /// mana ([CR 118.7g]), and each hybrid symbol as the half that the player who pays would choose
    /// ([CR 118.7e]): "If a cost is reduced by an amount of mana represented by a hybrid mana
    /// symbol, the player paying that cost chooses one half of that symbol at the time the cost
    /// reduction is applied". That is a color `cost` still has a symbol of, which is harder to pay
    /// than generic mana. A monocolored one, such as {2/W}, is two generic mana where `cost` has
    /// that many left, as [`ManaCost::reduced_by`] reads it. Its X counts as nothing.
    ///
    /// [CR 118.7e]: https://yawgatog.com/resources/magic-rules/#R1187e
    /// [CR 118.7g]: https://yawgatog.com/resources/magic-rules/#R1187g
    #[must_use]
    pub fn halves_reducing<S: SymbolCount>(self, cost: &ManaCost<u64, S>) -> ManaCost {
        let generic = self.generic.saturating_add(self.snow());
        let mut plain = ManaCost::new(generic, self.symbols);
        let left = |plain: &ManaCost, color: usize| {
            let has: u64 = cost.symbols[color].into();
            has.saturating_sub(plain.symbols[color].into())
        };
        for (pair, n) in self.hybrid.pairs() {
            let halves = || (0..5).filter(move |&color| pair & (1 << color) != 0);
            for _ in 0..n {
                let half = (halves().find(|&color| left(&plain, color) > 0))
                    .or_else(|| halves().find(|&color| cost.hybrid.colors() & (1 << color) != 0))
                    .or_else(|| halves().next());
                if let Some(color) = half {
                    plain.symbols[color] = plain.symbols[color].saturating_add(1);
                }
            }
        }
        if self.hybrid.has_monocolored() {
            // What is more than `cost` has of a type comes off its generic mana.
            let excess = |plain: &ManaCost| {
                let over = |color: usize| {
                    u64::from(plain.symbols[color]).saturating_sub(cost.symbols[color].into())
                };
                u64::from(plain.generic) + (0..6).map(over).sum::<u64>()
            };
            for color in 0..5 {
                for _ in 0..self.hybrid.monocolored().count(color) {
                    if cost.generic < excess(&plain) + 2 && left(&plain, color) > 0 {
                        plain.symbols[color] = plain.symbols[color].saturating_add(1);
                    } else {
                        plain.generic = plain.generic.saturating_add(2);
                    }
                }
            }
        }
        plain
    }

    /// The rest of [`ManaCost::reduced_by`] where either cost has monocolored hybrid symbols:
    /// `self` has lost the symbols `by`'s other symbols take, and `excess` is the generic mana
    /// those leave to take.
    #[cold]
    #[inline(never)]
    fn reduced_by_monocolored(self, by: &ManaCost, mut excess: u32) -> ManaCost {
        let mut cost = self;
        for color in 0..5 {
            for _ in 0..by.hybrid.monocolored().count(color) {
                let generic = u32::from(cost.generic).saturating_sub(excess);
                if generic < 2 && cost.symbols[color] > 0 {
                    cost.symbols[color] -= 1;
                } else {
                    excess += 2;
                }
            }
        }
        let less = u64::from(excess).saturating_sub(u64::from(cost.generic));
        cost.generic = u8::try_from(u32::from(cost.generic).saturating_sub(excess)).unwrap_or(0);
        if cost.hybrid.has_monocolored() {
            let (symbols, generic) = cost.hybrid.monocolored().reduced(less);
            cost.hybrid = cost.hybrid.with_monocolored(symbols);
            cost.generic = cost.generic.saturating_add(generic);
        }
        cost
    }
}

#[cfg(test)]
mod tests {
    use super::super::mana;

    #[test]
    fn colored_mana_reduces_its_own_symbols_and_then_generic() {
        assert_eq!(mana("{5}{R}").reduced_by(&mana("{2}{R}")), mana("{3}"));
        assert_eq!(mana("{5}{U}").reduced_by(&mana("{R}{R}")), mana("{3}{U}"));
        assert_eq!(mana("{1}{C}").reduced_by(&mana("{C}{C}")), mana(""));
    }

    #[test]
    fn hybrid_mana_reduces_its_pair_then_either_color_then_generic() {
        assert_eq!(mana("{4}{G/U}").reduced_by(&mana("{3}{G/U}")), mana("{1}"));
        assert_eq!(mana("{4}{U}").reduced_by(&mana("{G/U}")), mana("{4}"));
        assert_eq!(mana("{4}{W}").reduced_by(&mana("{G/U}")), mana("{3}{W}"));
    }

    #[test]
    fn monocolored_hybrid_mana_reduces_two_generic_or_its_color() {
        let by = mana("{2/W}{2/W}");
        assert_eq!(mana("{5}{W}").reduced_by(&by), mana("{1}{W}"));
        assert_eq!(mana("{3}{W}").reduced_by(&by), mana("{1}"));
        assert_eq!(mana("{1}{U}").reduced_by(&by), mana("{U}"));
    }

    #[test]
    fn snow_mana_reduces_generic_mana_and_no_snow_symbol() {
        assert_eq!(
            mana("{4}{S}").reduced_by(&mana("{1}{S}{S}")),
            mana("{1}{S}")
        );
        assert_eq!(mana("{S}{S}").reduced_by(&mana("{3}{S}")), mana("{S}{S}"));
    }

    #[test]
    fn a_hybrid_symbol_reduces_as_the_half_that_the_cost_has() {
        let halves = |by, cost| mana(by).halves_reducing(&mana(cost).map_generic(u64::from));
        assert_eq!(halves("{3}{R/G}", "{4}{R}{R}"), mana("{3}{R}"));
        assert_eq!(halves("{R}{B/R}", "{4}{R}"), mana("{R}{B}"));
        assert_eq!(halves("{1}{S}{S}", "{5}{B}"), mana("{3}"));
        assert_eq!(halves("{2/W}{2/W}", "{3}{W}"), mana("{2}{W}"));
        assert_eq!(halves("{X}{U}", "{5}{U}{U}"), mana("{U}"));
    }

    #[test]
    fn nothing_goes_below_zero() {
        assert_eq!(mana("{1}").reduced_by(&mana("{7}{B}{B}")), mana(""));
        assert_eq!(mana("{X}{R}").reduced_by(&mana("{2}{R}")), mana("{X}"));
    }
}
