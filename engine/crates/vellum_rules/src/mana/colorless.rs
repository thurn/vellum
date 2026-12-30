//! Paying the colored symbols of a cost with colorless mana, where the cost says that a player
//! may ([`ManaCost::paid_with_colorless`]), as "you may spend colorless mana as though it were
//! mana of any color to cast that spell" does, or has colorless hybrid symbols such as {C/W}
//! (see CR 107.4e).
//!
//! Implements: none. Turns such a cost into costs the rest of the payment solver reads.
//!
//! A colored symbol that colorless mana pays asks for the same mana as {C} does, so the cost is
//! paid when one of the costs with some of its colored symbols replaced by {C} is
//! ([`replaced`]). A payment one unit at a time takes one symbol for each colorless mana
//! ([`taking_one`]).

use vellum_card::Hybrid;
use vellum_card::mana::{HybridCounts as _, SymbolCount};

use super::KINDS;
use crate::card::{ManaColor, ManaCost};
use crate::layout::UnsignedNumber;

/// The index of colorless mana, after the five colors.
pub(super) const COLORLESS: usize = ManaColor::Colorless as usize;

/// The kinds of colored symbol a cost counts: each color, then each hybrid pair.
const SYMBOLS: usize = COLORLESS + Hybrid::PAIRS.len();

/// How many symbols of `kind` ([`SYMBOLS`]) `cost` has.
fn count<N, S: SymbolCount>(cost: &ManaCost<N, S>, kind: usize) -> u64 {
    if kind < COLORLESS {
        cost.symbols[kind].into()
    } else {
        cost.hybrid.count(kind - COLORLESS)
    }
}

/// How many symbols of `kind` ([`SYMBOLS`]) of `cost` colorless mana may pay.
fn payable<N, S: SymbolCount>(cost: &ManaCost<N, S>, kind: usize) -> u64 {
    if kind < COLORLESS {
        cost.colorless_payable(kind)
    } else if cost.hybrid.takes_colorless() {
        count(cost, kind)
    } else {
        0
    }
}

/// `cost` with `n` symbols of `kind` ([`SYMBOLS`]) fewer.
fn without<N, S: SymbolCount>(
    mut cost: ManaCost<N, S>,
    kind: usize,
    n: u64,
) -> Option<ManaCost<N, S>> {
    let left = count(&cost, kind).checked_sub(n)?;
    if n == 0 {
        // The hybrid symbols of a cost with none of this pair may be of another sort.
    } else if kind < COLORLESS {
        cost.symbols[kind] = S::try_from(left).ok()?;
    } else {
        cost.hybrid = cost.hybrid.try_with_count(kind - COLORLESS, left)?;
    }
    Some(cost)
}

/// The costs, without monocolored symbols, that `cost` can be paid as: with none, some or all
/// of the colored symbols that colorless mana may pay replaced by {C}, the one with none first.
/// `cost` alone where it does not let colorless mana pay them.
pub(super) fn replaced<N: Copy, S: SymbolCount>(
    cost: ManaCost<N, S>,
) -> impl Iterator<Item = ManaCost<N, S>> {
    let mut most = [0u64; SYMBOLS];
    if cost.colorless_pays_colored() {
        for (kind, most) in most.iter_mut().enumerate() {
            *most = payable(&cost, kind);
        }
    }
    let first = Some([0u64; SYMBOLS]);
    std::iter::successors(first, move |taken| {
        // The next of the numbers of each kind to replace, counted up from the first kind.
        let mut next = *taken;
        let kind = (0..SYMBOLS).find(|&kind| next[kind] < most[kind])?;
        next[..kind].fill(0);
        next[kind] += 1;
        Some(next)
    })
    .filter_map(move |taken| {
        let mut paid = cost.paid_with_own_colors().paid_with_colored_halves();
        for (kind, &n) in taken.iter().enumerate() {
            paid = without(paid, kind, n)?;
        }
        let more = taken.iter().fold(0, |sum: u64, &n| sum.saturating_add(n));
        let colorless: u64 = paid.symbols[COLORLESS].into();
        paid.symbols[COLORLESS] = S::try_from(colorless.checked_add(more)?).ok()?;
        Some(paid)
    })
}

/// What is left of `cost` once one colorless mana pays one of its colored symbols: a cost for
/// each kind of symbol it could pay, a whole {2/W} among them. None where the cost does not let
/// colorless mana pay them.
#[cold]
#[inline(never)]
pub(super) fn taking_one<N: UnsignedNumber, S: SymbolCount>(
    cost: ManaCost<N, S>,
) -> Vec<ManaCost<N, S>> {
    if !cost.colorless_pays_colored() {
        return Vec::new();
    }
    let any = cost.hybrid.takes_colorless();
    let monocolored = (0..COLORLESS).filter(|_| any).filter_map(|color| {
        let (left, generic) = cost.hybrid.monocolored().paying_color(color)?;
        let mut paid = cost;
        paid.hybrid = cost.hybrid.with_monocolored(left);
        paid.generic += N::from(generic);
        Some(paid)
    });
    (0..SYMBOLS)
        .filter_map(|kind| {
            if kind < COLORLESS {
                cost.paying_half_with_colorless(kind)
            } else if payable(&cost, kind) > 0 {
                without(cost, kind, 1)
            } else {
                None
            }
        })
        .chain(monocolored)
        .collect()
}

/// Whether `cost` has a colored symbol left that colorless mana may pay.
#[cold]
#[inline(never)]
pub(super) fn has_payable<N, S: SymbolCount>(cost: &ManaCost<N, S>) -> bool {
    (0..COLORLESS).any(|color| cost.colorless_payable(color) > 0)
        || (cost.hybrid.takes_colorless() && cost.has_colored_symbols())
}

/// Whether one unit of `kind` could pay a colored symbol of `cost` as colorless mana that is
/// spent as mana of any color, or as the colorless half of a hybrid symbol.
#[inline]
pub(super) fn may_take<N, S: SymbolCount>(cost: &ManaCost<N, S>, kind: usize) -> bool {
    debug_assert!(kind < KINDS, "a kind of mana");
    kind == COLORLESS && cost.colorless_pays_colored() && cost.symbols[COLORLESS] == S::NO_SYMBOLS
}

#[cfg(test)]
mod tests {
    use super::{replaced, taking_one};
    use crate::card::{ManaCost, mana};
    use crate::mana::Units;
    use crate::mana::pool::{helps, pay_unit};

    const W: u8 = 1;
    const U: u8 = 1 << 1;
    const C: u8 = 1 << 5;

    fn pays(cost: &str, of: &[(u8, u16)]) -> bool {
        let mut units = Units::<u16>::default();
        for &(kinds, n) in of {
            units.add(kinds, n);
        }
        let cost = mana(cost).paid_with_colorless();
        assert_eq!(units.pays(cost), units.groups().pays(cost));
        units.pays(cost)
    }

    #[test]
    fn a_colored_symbol_is_its_color_or_colorless_mana() {
        let costs: Vec<_> = replaced(mana("{1}{W}{W}{U}").paid_with_colorless()).collect();
        assert_eq!(costs.len(), 6);
        assert_eq!(costs[0], mana("{1}{W}{W}{U}"));
        assert!(costs.contains(&mana("{1}{W}{C}{C}")));
        assert!(costs.contains(&mana("{1}{C}{C}{C}")));
        assert_eq!(
            replaced(mana("{1}{W}")).collect::<Vec<_>>(),
            [mana("{1}{W}")]
        );
    }

    #[test]
    fn colorless_mana_pays_each_colored_symbol_and_another_color_does_not() {
        assert!(pays("{W}{U}", &[(C, 2)]));
        assert!(pays("{W}{U}", &[(C, 1), (U, 1)]));
        assert!(pays("{W}{U}", &[(C | W, 1), (U, 1)]));
        assert!(!pays("{W}{U}", &[(U, 2)]));
        assert!(!pays("{W}{W}", &[(U, 1), (C, 1)]));
        assert!(pays("{1}{W}", &[(U, 1), (C, 1)]));
        assert!(!pays("{C}{W}", &[(U, 1), (C, 1)]));
        assert!(pays("{C}{W}", &[(C, 2)]));
        assert!(pays("{W/B}{W/B}", &[(C, 1), (W, 1)]));
        assert!(pays("{2/W}{2/W}", &[(C, 2)]));
        assert!(!pays("{2/W}{2/W}", &[(C, 1), (U, 1)]));
    }

    #[test]
    fn a_colorless_hybrid_symbol_is_paid_with_its_color_or_colorless_mana_alone() {
        const R: u8 = 1 << 3;
        let pays = |cost: &str, of: &[(u8, u16)]| {
            let mut units = Units::<u16>::default();
            for &(kinds, n) in of {
                units.add(kinds, n);
            }
            assert_eq!(units.pays(mana(cost)), units.groups().pays(mana(cost)));
            units.pays(mana(cost))
        };
        for (kind, paid) in [(W, true), (C, true), (U, false), (R, false)] {
            assert_eq!(pays("{C/W}", &[(kind, 1)]), paid, "{kind:b}");
        }
        let ulalek = "{C/W}{C/U}{C/B}{C/R}{C/G}";
        assert!(pays(ulalek, &[(C, 5)]));
        assert!(pays(ulalek, &[(0b1_1111, 5)]));
        assert!(pays(ulalek, &[(C, 3), (W, 1), (U, 1)]));
        assert!(!pays(ulalek, &[(C, 3), (W, 2)]));
        // Only the hybrid symbol takes colorless mana.
        assert!(pays("{W}{C/W}", &[(W, 1), (C, 1)]));
        assert!(!pays("{W}{C/W}", &[(C, 2)]));
        assert!(!pays("{C}{C/W}", &[(W, 2)]));
    }

    #[test]
    fn a_unit_at_a_time_pays_colorless_hybrid_symbols() {
        let cost = mana("{1}{W}{C/W}{U}");
        assert_eq!(taking_one(cost), [mana("{1}{W}{U}")]);
        assert!(helps(mana("{C/W}"), 5) && helps(mana("{C/W}"), 0));
        assert!(!helps(mana("{C/W}"), 1));
        let mut left = mana("{W}{C/W}");
        assert!(pay_unit(&mut left, 0) && pay_unit(&mut left, 5));
        assert!(left.is_zero() && !helps(left, 5) && !pay_unit(&mut left, 5));
        let mut left = mana("{W}{C/W}");
        assert!(pay_unit(&mut left, 5) && !pay_unit(&mut left, 5));
        assert!(pay_unit(&mut left, 0) && left.is_zero());
    }

    #[test]
    fn one_colorless_mana_takes_one_symbol() {
        let cost = mana("{1}{W}{U}").paid_with_colorless();
        let left = ["{1}{U}", "{1}{W}"].map(|cost| mana(cost).paid_with_colorless());
        assert_eq!(taking_one(cost), left);
        assert!(helps(cost, 5) && helps(mana("{2/W}").paid_with_colorless(), 5));
        assert!(!helps(mana("{W}").paid_with_colorless(), 1));
        let mut left = mana("{W/B}{C}").paid_with_colorless();
        assert!(pay_unit(&mut left, 5) && pay_unit(&mut left, 5));
        assert!(left.is_zero() && !pay_unit(&mut left, 5));
        assert!(taking_one::<u8, u8>(ManaCost::NONE).is_empty());
    }
}
