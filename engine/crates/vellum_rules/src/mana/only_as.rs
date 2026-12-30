//! Paying the {C} symbols of a cost with colored mana, where its payer may spend mana of all colors
//! but one only as though it were colorless mana ([`ManaCost::paid_only_as`]), as Celestial Dawn's
//! controller does.
//!
//! Implements: none. Turns such a cost into costs the rest of the payment solver reads.

use vellum_card::Hybrid;
use vellum_card::mana::{HybridCounts as _, SymbolCount};

use super::colorless::COLORLESS;
use crate::card::ManaCost;

/// The costs that `cost` can be paid as: with each number of its {C} symbols replaced by hybrid
/// symbols of the four colors that pay them too, the one with none first. `cost` alone where colored
/// mana pays none.
pub(super) fn replaced<N: Copy, S: SymbolCount>(
    mut cost: ManaCost<N, S>,
) -> impl Iterator<Item = ManaCost<N, S>> {
    let only = cost.hybrid.only_color();
    cost.hybrid = cost.hybrid.with_only_color(None);
    let others = only.map_or_else(Vec::new, |only| with_pairs(cost, only.into()));
    std::iter::once(cost).chain(others)
}

/// `cost` with one or more of its {C} symbols replaced by symbols of two pairs that the colors but
/// the one at `only` make.
#[cold]
#[inline(never)]
fn with_pairs<N: Copy, S: SymbolCount>(cost: ManaCost<N, S>, only: usize) -> Vec<ManaCost<N, S>> {
    let mut colors = (0..COLORLESS).filter(|&color| color != only);
    let mut next_two = || {
        let two = (colors.by_ref().take(2)).fold(0, |two, color| two | 1 << color);
        Hybrid::pair(two).expect("two colors make a pair")
    };
    let (first, second) = (next_two(), next_two());
    let most: u64 = cost.symbols[COLORLESS].into();
    (1..=most)
        .flat_map(|taken| (0..=taken).map(move |of_first| (of_first, taken - of_first)))
        .filter_map(|(of_first, of_second)| {
            let mut paid = cost;
            paid.symbols[COLORLESS] = S::try_from(most - of_first - of_second).ok()?;
            let hybrid = paid.hybrid;
            let hybrid = hybrid.try_with_count(first, hybrid.count(first) + of_first)?;
            paid.hybrid = hybrid.try_with_count(second, hybrid.count(second) + of_second)?;
            Some(paid)
        })
        .collect()
}

/// Whether one unit of `kind` could pay a {C} symbol of `cost` as mana that is spent as colorless
/// mana.
pub(super) fn may_take<N, S: SymbolCount>(cost: &ManaCost<N, S>, kind: usize) -> bool {
    cost.symbols[COLORLESS] != S::NO_SYMBOLS
        && (cost.hybrid.only_color()).is_some_and(|only| usize::from(only) != kind)
}

#[cfg(test)]
mod tests {
    use super::replaced;
    use crate::card::{ManaColor, mana};
    use crate::mana::Units;
    use crate::mana::pool::{helps, pay_unit};

    const W: u8 = 1;
    const U: u8 = 1 << 1;
    const B: u8 = 1 << 2;
    const R: u8 = 1 << 3;
    const G: u8 = 1 << 4;
    const C: u8 = 1 << 5;

    fn pays(cost: &str, of: &[u8]) -> bool {
        let mut units = Units::<u16>::default();
        for &kinds in of {
            units.add(kinds, 1);
        }
        let cost = mana(cost).paid_only_as(ManaColor::White);
        assert_eq!(units.pays(cost), units.groups().pays(cost));
        units.pays(cost)
    }

    #[test]
    fn white_mana_pays_colored_symbols_and_other_mana_the_rest() {
        assert!(pays("{B}{G}", &[W, W]));
        assert!(!pays("{B}{G}", &[B, G]));
        assert!(!pays("{B}", &[C]));
        assert!(pays("{1}{B}", &[G, W]));
        assert!(pays("{2}", &[W, R]));
        assert!(pays("{2/B}", &[W]) && pays("{2/B}", &[B, G]) && !pays("{2/B}", &[B]));
        assert!(pays("{U/R}", &[W]) && !pays("{U/R}", &[U]));
        for kind in [W, U, G, C] {
            assert!(pays("{C/U}", &[kind]), "{kind:b}");
        }
    }

    #[test]
    fn all_mana_but_white_pays_a_colorless_symbol() {
        for kind in [U, B, R, G, C] {
            assert!(pays("{C}", &[kind]), "{kind:b}");
        }
        assert!(!pays("{C}", &[W]));
        assert!(pays("{C}{C}{C}", &[U, G, C]));
        assert!(pays("{C}{R}", &[W | G, W]));
        assert!(!pays("{C}{R}", &[W, W]));
    }

    #[test]
    fn one_unit_pays_a_colorless_symbol_first() {
        let mut left = mana("{1}{C}{B}").paid_only_as(ManaColor::White);
        assert!(helps(left, 4) && pay_unit(&mut left, 4));
        assert_eq!(left.symbols[5], 0);
        assert!(pay_unit(&mut left, 4) && !helps(left, 4) && !pay_unit(&mut left, 4));
        assert!(pay_unit(&mut left, 0) && left.is_zero());
        let plain = mana("{1}{C}");
        assert_eq!(replaced(plain).collect::<Vec<_>>(), [plain]);
        let colorless = mana("{C}").paid_only_as(ManaColor::White);
        assert!(!helps(colorless, 0));
    }
}
