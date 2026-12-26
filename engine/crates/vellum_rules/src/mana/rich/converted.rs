//! Which X a payment has a use for, of a mana ability that turns X mana into X mana of other kinds
//! ([`super::super::announced`]): only as much as the symbols that ask for a kind of mana.
//!
//! Implements: none. Bounds the activations `mana::rich` searches.

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::UnsignedNumber;

use super::{Extra, RichActivation};
use crate::card::ManaCost;
use crate::layout::Layout;
use crate::mana::KINDS;

/// How much mana of each kind the symbols of a cost, and of the prices of the mana abilities that
/// could pay it, may ask for. A hybrid symbol counts for each color it may be paid with.
pub(super) struct Asked {
    kinds: [u64; KINDS],
    total: u64,
}

impl Asked {
    #[cold]
    #[inline(never)]
    pub(super) fn of<L: Layout>(
        extras: &[Extra<L>],
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> Self {
        let mut asked = Asked {
            kinds: [0; KINDS],
            total: 0,
        };
        asked.add(cost, 1);
        for extra in extras {
            for act in &extra.activations {
                asked.add(act.price, extra.count.into());
            }
        }
        asked
    }

    fn add(&mut self, cost: ManaCost<impl UnsignedNumber, impl SymbolCount>, times: u64) {
        let symbols: [u64; KINDS] = cost.symbols.map(Into::into);
        let hybrid = cost.payment_symbols() - symbols.iter().sum::<u64>();
        let colors = cost.hybrid.colors();
        for (k, (asked, n)) in self.kinds.iter_mut().zip(symbols).enumerate() {
            let either = if colors & (1 << k) != 0 { hybrid } else { 0 };
            *asked = asked.saturating_add((n + either).saturating_mul(times));
        }
        let all = (symbols.iter().sum::<u64>() + hybrid).saturating_mul(times);
        self.total = self.total.saturating_add(all);
    }

    /// Whether a payment may have a use for `act`: always, but for one that turns X mana into no
    /// more mana than X, which needs none that no symbol asks for: the mana that paid for that part
    /// of X pays the generic part of the cost as well. One whose price is reduced makes that much
    /// more than it takes, which pays generic mana too.
    pub(super) fn uses<M: UnsignedNumber>(&self, act: &RichActivation<M>) -> bool {
        !exchanges_x(act) || u64::from(act.x) <= self.total.saturating_add(gain(act))
    }

    /// [`Asked::uses`] for `act` making `made`.
    pub(super) fn uses_made<M: UnsignedNumber>(
        &self,
        act: &RichActivation<M>,
        made: &[M; KINDS],
    ) -> bool {
        let unasked = || {
            (made.iter().zip(self.kinds))
                .map(|(n, asked)| n.to_u64().saturating_sub(asked))
                .fold(0, u64::saturating_add)
        };
        !exchanges_x(act) || unasked() <= gain(act)
    }
}

/// Whether `act` has an X and makes no more mana than X.
fn exchanges_x<M: UnsignedNumber>(act: &RichActivation<M>) -> bool {
    act.x > 0 && act.total_mana() <= act.x.into()
}

/// How much more mana `act` makes than its price takes.
fn gain<M: UnsignedNumber>(act: &RichActivation<M>) -> u64 {
    act.total_mana().saturating_sub(act.price.total(0))
}
