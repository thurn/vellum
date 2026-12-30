//! An even division among targets.
//!
//! Implements: none. Reads an amount a card defines (see CR 608.2b).

use vellum_card::{DividedTotal, SpecIx};
use vellum_kernel::Number;

use super::Scene;
use crate::fixed::Full;
use crate::layout::Layout;

impl<L: Layout> Scene<'_, L> {
    /// [`Amount::DividedEvenly`]: the total over the targets of `spec` still legal
    /// (see [CR 608.2b]): "Illegal targets, if any, won't be affected by parts of a resolving
    /// spell's effect for which they're illegal." The division is of those, rounded down.
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[cold]
    #[inline(never)]
    pub(super) fn divided_evenly(&self, spec: SpecIx, total: DividedTotal) -> Result<i64, Full> {
        let total = match total {
            DividedTotal::Fixed(n) => i64::from(n),
            DividedTotal::X => self.x.to_i64(),
            DividedTotal::Carried => self.value(vellum_card::Amount::Carried)?,
            DividedTotal::Of(amount) | DividedTotal::UpTo(amount) => self.value(*amount)?,
        };
        let legal = self.targets(spec).count();
        Ok(i64::try_from(legal)
            .ok()
            .and_then(|legal| total.max(0).checked_div(legal))
            .unwrap_or(0))
    }
}
