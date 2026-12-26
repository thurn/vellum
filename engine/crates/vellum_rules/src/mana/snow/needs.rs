//! Which mana pays which symbols of a cost where it matters what made the mana: beside {U}, one
//! blue mana from a snow source could pay either {U} or {S} and not both, and mana from snow sources
//! that is spent "as though it were mana of any color" pays the symbols of every color.
//!
//! A plan is searched for with such symbols read as generic mana ([`relaxed`]). Whether the mana it
//! spends pays the cost is then a matching of symbols to mana ([`Needs::paid_by`]).
//!
//! Implements: none. The module above declares the rule.

use vellum_card::Hybrid;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::UnsignedNumber;

use crate::card::ManaCost;
use crate::mana::KINDS;
use crate::mana::colors::COLORS;

/// Beside a bit for each kind of mana, the bit of mana that a snow source made.
const SNOW: u8 = 1 << KINDS;

/// The symbols of a cost, as the mana spent on it has to pay them.
#[derive(Clone, Copy, Debug)]
pub(in crate::mana) struct Needs {
    symbols: [u64; KINDS],
    /// The hybrid symbols of each pair of [`Hybrid::PAIRS`].
    pairs: [u64; Hybrid::PAIRS.len()],
    snow: u64,
    generic: u64,
    /// Whether mana of a snow source may be spent as though it were mana of any color.
    any_color: bool,
}

/// Mana of one source, or some of the floating mana.
#[derive(Clone, Copy, Debug)]
pub(in crate::mana) struct Mana {
    /// The kinds it may be, a bit each.
    pub(in crate::mana) kinds: u8,
    /// Whether a snow source makes it.
    pub(in crate::mana) snow: bool,
    /// How much there is.
    pub(in crate::mana) most: u64,
    /// How much of it is spent at the least: a plan spends one mana of each source it taps.
    pub(in crate::mana) least: u64,
}

impl Mana {
    /// `n` mana, all of it spent.
    pub(in crate::mana) fn spent(kinds: u8, snow: bool, n: u64) -> Mana {
        let (most, least) = (n, n);
        Mana {
            kinds,
            snow,
            most,
            least,
        }
    }
}

impl Needs {
    pub(in crate::mana) fn of(
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        any_color: bool,
    ) -> Needs {
        debug_assert!(!cost.has_other_ways(), "each way to pay it is a cost");
        Needs {
            symbols: cost.symbols.map(Into::into),
            pairs: std::array::from_fn(|pair| cost.hybrid.count(pair)),
            snow: cost.snow().into(),
            generic: cost.generic.to_u64(),
            any_color,
        }
    }

    /// How many {S} symbols there are.
    pub(in crate::mana) fn snow(&self) -> u64 {
        self.snow
    }

    /// Whether how much of the mana spent is snow mana does not say alone that it pays the cost.
    pub(in crate::mana) fn need_matching(&self) -> bool {
        self.any_color || (self.snow > 0 && self.specific() > self.snow)
    }

    /// How many symbols are not generic mana.
    fn specific(&self) -> u64 {
        (self.symbols.iter().chain(&self.pairs)).fold(self.snow, |sum, &n| sum.saturating_add(n))
    }

    /// The symbols that `mana` could pay, a bit for each kind and [`SNOW`].
    fn paid(&self, mana: &Mana) -> u8 {
        match (mana.snow, self.any_color) {
            (false, _) => mana.kinds,
            (true, false) => mana.kinds | SNOW,
            (true, true) => mana.kinds | SNOW | COLORS,
        }
    }

    /// How many symbols other than generic mana can't be paid at once with `amount` of each of
    /// `mana`. By Hall's theorem that is the most by which the symbols that only some set of
    /// mana pays outnumber that mana.
    fn unpaid(&self, mana: &[Mana], amount: fn(&Mana) -> u64) -> u64 {
        (0..=(SNOW | (SNOW - 1)))
            .map(|set| {
                let within = |kinds: u8| kinds & !set == 0;
                let symbols = (self.symbols.iter().enumerate())
                    .filter(|&(kind, _)| within(1 << kind))
                    .chain(
                        (self.pairs.iter().enumerate())
                            .filter(|&(pair, _)| within(Hybrid::PAIRS[pair])),
                    )
                    .fold(0u64, |sum, (_, &n)| sum.saturating_add(n))
                    .saturating_add(if within(SNOW) { self.snow } else { 0 });
                let pays = (mana.iter())
                    .filter(|m| self.paid(m) & set != 0)
                    .fold(0u64, |sum, m| sum.saturating_add(amount(m)));
                symbols.saturating_sub(pays)
            })
            .max()
            .unwrap_or(0)
    }

    /// Whether some way to spend `mana` pays the cost: each symbol with one mana that may pay it,
    /// and all of the mana that has to be spent. If one matching pays every symbol and another
    /// spends all of that mana, one does both.
    pub(in crate::mana) fn paid_by(&self, mana: &[Mana]) -> bool {
        let all = |amount: fn(&Mana) -> u64| {
            (mana.iter()).fold(0u64, |sum, m| sum.saturating_add(amount(m)))
        };
        let (specific, least) = (self.specific(), all(|m| m.least));
        all(|m| m.most) >= specific.saturating_add(self.generic)
            && self.unpaid(mana, |m| m.most) == 0
            && least.saturating_sub(self.generic)
                <= specific.saturating_sub(self.unpaid(mana, |m| m.least))
    }
}

/// `cost` as the search for plans reads it: each {S} as one generic mana, and where mana of snow
/// sources may be spent as mana of any color (`any_color`), each colored and hybrid symbol too.
#[inline]
pub(in crate::mana) fn relaxed<N: UnsignedNumber, S: SymbolCount>(
    cost: ManaCost<N, S>,
    any_color: bool,
) -> ManaCost<N, S> {
    let snow = cost.snow();
    if snow == 0 && !any_color {
        return cost;
    }
    let (colored, mut plain) = if any_color {
        cost.in_any_color()
    } else {
        (0, cost)
    };
    plain = plain.with_snow(0);
    let more = N::try_from_u64(colored.saturating_add(snow.into())).unwrap_or(N::MAX);
    plain.generic = plain.generic.checked_add(more).unwrap_or(N::MAX);
    plain
}

#[cfg(test)]
mod tests {
    use super::{Mana, Needs, relaxed};
    use crate::card::mana;

    const W: u8 = 1;
    const U: u8 = 1 << 1;
    const G: u8 = 1 << 4;
    const C: u8 = 1 << 5;

    fn paid(cost: &str, any_color: bool, of: &[(u8, bool, u64)]) -> bool {
        let units: Vec<_> = of
            .iter()
            .map(|&(k, snow, n)| Mana::spent(k, snow, n))
            .collect();
        Needs::of(mana(cost), any_color).paid_by(&units)
    }

    #[test]
    fn one_snow_mana_pays_one_symbol() {
        assert!(!paid("{U}{S}", false, &[(U, true, 1), (W, false, 1)]));
        assert!(paid("{U}{S}", false, &[(U, true, 1), (U, false, 1)]));
        assert!(paid("{U}{S}", false, &[(U, false, 1), (W, true, 1)]));
        assert!(paid("{U}{S}", false, &[(U, true, 2)]));
        assert!(!paid("{C}{S}", false, &[(C, true, 1), (U, false, 1)]));
        assert!(paid("{1}{U}{S}", false, &[(U, true, 2), (W, false, 1)]));
    }

    #[test]
    fn snow_mana_of_any_type_pays_colored_symbols_and_no_colorless_one() {
        assert!(paid("{G}{W/U}", true, &[(C, true, 2)]));
        assert!(!paid("{G}{G}", true, &[(C, true, 1), (U, false, 1)]));
        assert!(paid("{G}{G}", true, &[(C, true, 1), (G, false, 1)]));
        assert!(!paid("{C}", true, &[(U, true, 1)]));
        assert!(!paid("{G}{S}", true, &[(U, true, 1), (U, false, 1)]));
        assert!(!paid("{G}{G}", false, &[(C, true, 2)]));
    }

    /// Two sources of two mana each, tapped for {S}{S}, leave the source that is not snow with
    /// nothing to pay.
    #[test]
    fn each_source_tapped_has_to_pay_for_something() {
        let two = |snow| Mana {
            kinds: C,
            snow,
            most: 2,
            least: 1,
        };
        let needs = |cost| Needs::of(mana(cost), false);
        assert!(!needs("{S}{S}").paid_by(&[two(true), two(false)]));
        assert!(needs("{1}{S}{S}").paid_by(&[two(true), two(false)]));
        assert!(needs("{S}{S}").paid_by(&[two(true)]));
    }

    #[test]
    fn a_search_reads_the_symbols_as_generic_mana() {
        assert_eq!(relaxed(mana("{1}{U}{S}"), false), mana("{2}{U}"));
        assert_eq!(relaxed(mana("{1}{U}{C}{S}"), true), mana("{3}{C}"));
        assert_eq!(relaxed(mana("{W/U}"), true), mana("{1}"));
        assert_eq!(relaxed(mana("{1}{U}"), false), mana("{1}{U}"));
    }
}
