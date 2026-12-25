//! Paying the colored symbols of a cost with colorless mana, where the cost says that a player
//! may ([`ManaCost::paid_with_colorless`]), as "you may spend colorless mana as though it were
//! mana of any color to cast that spell" does.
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
/// of its colored symbols replaced by {C}, the one with none first. `cost` alone where it does not
/// let colorless mana pay them.
pub(super) fn replaced<N: Copy, S: SymbolCount>(
    cost: ManaCost<N, S>,
) -> impl Iterator<Item = ManaCost<N, S>> {
    let mut most = [0u64; SYMBOLS];
    if cost.colorless_pays_colored() {
        for (kind, most) in most.iter_mut().enumerate() {
            *most = count(&cost, kind);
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
        let mut paid = cost.paid_with_own_colors();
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
    let monocolored = (0..COLORLESS).filter_map(|color| {
        let (left, generic) = cost.hybrid.monocolored().paying_color(color)?;
        let mut paid = cost;
        paid.hybrid = cost.hybrid.with_monocolored(left);
        paid.generic += N::from(generic);
        Some(paid)
    });
    (0..SYMBOLS)
        .filter_map(|kind| without(cost, kind, 1))
        .chain(monocolored)
        .collect()
}

/// Whether one unit of `kind` could pay a colored symbol of `cost` as colorless mana that is
/// spent as mana of any color.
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
