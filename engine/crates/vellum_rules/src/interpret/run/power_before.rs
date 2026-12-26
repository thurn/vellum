//! The power a resolving ability's source had before an instruction modified it, which "when its
//! power becomes 20 this way" compares with the power it has after.
//!
//! Implements: none. The rules of the effects themselves belong to the module that starts them.

use crate::interpret::Run;
use crate::layout::Layout;

impl<L: Layout> Run<'_, '_, L> {
    /// Keeps the power the source has before an instruction changes it, or none if it has left
    /// ([`vellum_card::Condition::PowerBecameThisWay`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn keep_power_before(&mut self) {
        let source = self.scene().source();
        self.registers.power_before = source.map(|of| self.state().power(self.game.table, of.slot));
    }
}
