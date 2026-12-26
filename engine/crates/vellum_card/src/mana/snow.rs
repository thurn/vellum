//! The snow symbols of a cost, {S}.

use super::{HybridCounts as _, ManaCost, SymbolCount};

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// How many {S} symbols it has ([CR 107.4h]): "When used in a cost, the snow mana symbol {S}
    /// represents a cost that can be paid with one mana of any type produced by a snow source (see
    /// rule 106.3)." Each is one mana of its mana value and of [`ManaCost::total`]. It has no
    /// color: "Snow is neither a color nor a type of mana."
    ///
    /// [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h
    #[inline]
    pub fn snow(&self) -> u8 {
        self.hybrid.snow()
    }

    /// The same with `n` {S} symbols. A cost holds them beside no hybrid or Phyrexian symbols, whose
    /// place they take.
    #[must_use]
    pub fn with_snow(mut self, n: u8) -> ManaCost<N, S> {
        self.hybrid = self.hybrid.with_snow(n);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::HybridCounts;
    use crate::mana;

    #[test]
    fn a_snow_symbol_is_one_mana_of_no_color() {
        for (cost, snow, value) in [("{S}", 1, 1), ("{1}{S}", 1, 2), ("{S}{S}{S}", 3, 3)] {
            let cost = mana(cost);
            assert_eq!((cost.snow(), cost.mana_value()), (snow, value));
            assert_eq!((cost.total(0), cost.color_bits()), (value.into(), 0));
            assert_eq!((cost.phyrexian(), cost.hybrid.pairs().count()), (0, 0));
            assert!(!cost.is_empty() && !cost.is_zero() && !cost.has_other_ways());
            assert!(!cost.has_colored_symbols());
        }
        assert_eq!(mana("{2}").snow(), 0);
        assert_eq!(mana("{B/P}").snow(), 0);
        assert_eq!(mana("{G/U/P}").snow(), 0);
        assert_eq!(mana("{2/W}{2/U}").snow(), 0);
        let colorless = mana("{2/W}{2/G}{2/G}").paid_with_colorless();
        assert_eq!(colorless.snow(), 0);
    }

    #[test]
    fn snow_symbols_stay_as_other_symbols_become_generic() {
        let cost = mana("{1}{U}{C}{S}{S}");
        assert_eq!(cost.as_any_color(), mana("{2}{C}{S}{S}"));
        let wide = cost.map_generic(u64::from);
        assert_eq!(wide.as_any_type().prompt_cost(), mana("{3}{S}{S}"));
        let (colored, left) = cost.in_any_color();
        assert_eq!((colored, left), (1, mana("{1}{C}{S}{S}")));
        assert_eq!(cost.paying_life(1), cost);
        assert_eq!(cost.paid_with_own_colors(), cost);
        assert_eq!(cost.with_x(4), cost);
    }

    #[test]
    fn snow_symbols_add_up() {
        assert_eq!(
            mana("{1}{S}").plus(mana("{U}{S}{S}")),
            mana("{1}{U}{S}{S}{S}")
        );
        assert_eq!(mana("{S}").plus(mana("{2}")), mana("{2}{S}"));
        // Beside {S}, what another symbol costs is kept and which mana pays it is not.
        assert_eq!(mana("{S}").plus(mana("{W/U}")), mana("{1}{S}"));
        assert_eq!(mana("{2/W}").plus(mana("{S}")), mana("{2}{S}"));
        assert_eq!(mana("{S}").plus(mana("{B/P}")).total(0), 2);
    }

    #[test]
    fn a_wide_payment_keeps_snow_symbols() {
        let cost = mana("{1}{S}{S}");
        let wide = cost.try_map_symbols::<u64>().expect("more room");
        assert_eq!((wide.snow(), wide.total(0)), (2, 3));
        assert!(!HybridCounts::is_empty(wide.hybrid));
        assert_eq!(wide.prompt_cost(), cost);
        assert_eq!(
            wide.with_snow(1).try_map_symbols::<u8>(),
            Some(mana("{1}{S}"))
        );
        assert_eq!(wide.with_snow(0).prompt_cost(), mana("{1}"));
        assert!(format!("{cost:?}").contains("snow: 2"));
    }
}
