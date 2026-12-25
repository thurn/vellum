//! The symbols of a color in a cost that life pays for, under a rule that lets it
//! ([`crate::Governed::LifeForMana`]).

use std::ops::AddAssign;

use super::{Hybrid, HybridCounts as _, ManaColor, ManaCost, SymbolCount};

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// How many of its symbols one mana of `color` pays: the plain ones, the Phyrexian ones, which
    /// are held as plain ones, and the hybrid ones with a half of the color ([CR 107.4e]): "Each
    /// one represents a cost that can be paid in one of two ways, as represented by the two halves
    /// of the symbol."
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    pub fn symbols_of(&self, color: ManaColor) -> u64 {
        let plain: u64 = self.symbols[color.index()].into();
        if self.hybrid.is_empty() || matches!(color, ManaColor::Colorless) {
            return plain;
        }
        let pairs = (self.hybrid.pairs())
            .filter(|&(pair, _)| pair & (1 << color.index()) != 0)
            .map(|(_, count)| count)
            .fold(0, u64::saturating_add);
        let monocolored = u64::from(self.hybrid.monocolored().count(color.index()));
        plain.saturating_add(pairs).saturating_add(monocolored)
    }
}

impl<N: From<u8> + AddAssign, S: SymbolCount> ManaCost<N, S> {
    /// The cost left once life pays for `life` of its symbols of `color`, at most as many as it has
    /// ([`ManaCost::symbols_of`]). The plain ones go first and then the hybrid ones, since any mana
    /// that pays for a plain symbol pays for a hybrid one in its place. Hybrid ones of two pairs, as
    /// Evelyn, the Covetous has, go in the order of [`Hybrid::PAIRS`], so a player who can pay for
    /// only the first with mana must pay life for both. Its Phyrexian symbols of
    /// the color are then ordinary ones: `life` counts those paid with life.
    #[must_use]
    pub fn paying_life_of(mut self, color: ManaColor, life: u8) -> ManaCost<N, S> {
        let at = color.index();
        if self.phyrexian_color() == Some(at) {
            self.hybrid = self.hybrid.with_phyrexian(0);
        }
        let plain: u64 = self.symbols[at].into();
        let taken = u8::try_from(plain).unwrap_or(u8::MAX).min(life);
        self.symbols[at] -= S::from(taken);
        let mut left = life - taken;
        if left == 0 || self.hybrid.is_empty() || at >= 5 {
            return self;
        }
        for (index, pair) in Hybrid::PAIRS.into_iter().enumerate() {
            let count = self.hybrid.count(index);
            if pair & (1 << at) == 0 || count == 0 {
                continue;
            }
            let taken = u8::try_from(count).unwrap_or(u8::MAX).min(left);
            self.hybrid = (self.hybrid)
                .try_with_count(index, count - u64::from(taken))
                .expect("a smaller count fits");
            left -= taken;
        }
        while left > 0
            && let Some((symbols, generic)) = self.hybrid.monocolored().paying_color(at)
        {
            self.hybrid = self.hybrid.with_monocolored(symbols);
            self.generic += N::from(generic);
            left -= 1;
        }
        self
    }

    /// The cost with `less` fewer of its symbols of `color`, at most as many as it has, for a
    /// reduction of it by that color alone. They go in the order of [`ManaCost::paying_life_of`],
    /// but a Phyrexian symbol that is left stays one.
    #[must_use]
    pub fn less_symbols_of(self, color: ManaColor, less: u8) -> ManaCost<N, S> {
        if less == 0 {
            return self;
        }
        let (phyrexian, of) = (self.phyrexian(), self.phyrexian_color());
        let mut left = self.paying_life_of(color, less);
        left.hybrid = left.hybrid.with_phyrexian(phyrexian);
        left.with_phyrexian_among(of)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ManaColor, ManaCost, mana};

    #[test]
    fn a_phyrexian_symbol_left_by_a_reduction_stays_one() {
        let cost = mana("{1}{B/P}{B/P}");
        assert_eq!(cost.less_symbols_of(BLACK, 0), cost);
        assert_eq!(cost.less_symbols_of(BLACK, 1), mana("{1}{B/P}"));
        assert_eq!(cost.less_symbols_of(BLACK, 2), mana("{1}"));
        let omnath = mana("{W}{U}{B/P}{R}{G}");
        assert_eq!(
            omnath.less_symbols_of(ManaColor::Green, 1),
            mana("{W}{U}{B/P}{R}")
        );
        assert_eq!(omnath.less_symbols_of(BLACK, 1), mana("{W}{U}{R}{G}"));
        assert_eq!(mana("{B}{B/R}").less_symbols_of(BLACK, 1), mana("{B/R}"));
    }

    const BLACK: ManaColor = ManaColor::Black;

    fn left(cost: ManaCost, life: u8) -> ManaCost {
        cost.paying_life_of(BLACK, life)
    }

    #[test]
    fn generic_mana_and_other_colors_are_no_symbols_of_the_color() {
        assert_eq!(mana("{7}{R}{C}").symbols_of(BLACK), 0);
        assert_eq!(left(mana("{7}{R}{C}"), 2), mana("{7}{R}{C}"));
    }

    #[test]
    fn plain_symbols_go_before_hybrid_ones() {
        let cost = mana("{1}{B}{B/R}{B/R}");
        assert_eq!(cost.symbols_of(BLACK), 3);
        assert_eq!(left(cost, 1), mana("{1}{B/R}{B/R}"));
        assert_eq!(left(cost, 2), mana("{1}{B/R}"));
        assert_eq!(left(cost, 3), mana("{1}"));
    }

    #[test]
    fn a_phyrexian_symbol_of_the_color_counts_once() {
        let cost = mana("{1}{B/P}{B/P}");
        assert_eq!(cost.symbols_of(BLACK), 2);
        assert_eq!(left(cost, 0), mana("{1}{B}{B}"));
        assert_eq!(left(cost, 1), mana("{1}{B}"));
        assert_eq!(left(cost, 2), mana("{1}"));
    }

    #[test]
    fn a_monocolored_symbol_is_paid_as_its_color() {
        let cost = mana("{2/B}{2/B}");
        assert_eq!(cost.symbols_of(BLACK), 2);
        assert_eq!(left(cost, 1), mana("{2/B}"));
        assert!(left(cost, 2).is_zero());
    }
}
