//! Which of the mana that a sequence leaves in the pool a plan spends, where what made the mana says
//! whether it pays, as it does for {S}: beside a snow land, a Signet's two mana pay {2} and not {1}{S}.
//!
//! Implements: none. Finds plans for the payments of `mana::snow`.

use vellum_kernel::Number as _;

use super::super::payability::each_pool_payment;
use super::super::walk::Chosen;
use super::super::{KINDS, Step};
use super::PlanSearch;
use crate::card::ManaCost;
use crate::layout::Layout;

impl<L: Layout> PlanSearch<'_, L> {
    /// Tries each way to pay `rest`, the cost but for what restricted mana pays, from `pool` until one
    /// spends mana that pays it, which it offers: whether there is one, or `None` where a printed cost
    /// can't hold `rest`.
    #[cold]
    #[inline(never)]
    pub(super) fn pay_by_source(
        &mut self,
        ch: &Chosen<L>,
        pool: [L::Mana; KINDS],
        steps: &[Step<L::Mana>],
        rest: ManaCost<u64, u64>,
        restricted_spend: [u32; KINDS],
    ) -> Option<bool> {
        let generic = u8::try_from(rest.generic).ok()?;
        let rest: ManaCost = rest.map_generic(|_| generic).try_map_symbols()?;
        let mut paid = false;
        let ways = each_pool_payment(pool, rest, &mut |spend, _| {
            self.weighed += 1;
            let spend = spend.map(|n| L::Mana::try_from_i64(n.into()).expect("mana of the pool"));
            paid = self.offer_spend(ch, pool, steps, rest, spend, restricted_spend);
            Ok(!paid && !self.done() && !self.enough())
        });
        self.full |= ways.is_err();
        Some(paid)
    }
}
