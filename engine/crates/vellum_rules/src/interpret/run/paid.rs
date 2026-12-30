//! What a resolution has had paid, for the instructions that follow.
//!
//! Implements: none. The payments themselves are those of `casting::payment::optional`.

use super::Run;
use crate::layout::Layout;

impl<L: Layout> Run<'_, '_, L> {
    /// Keeps how many counters a payment of any number of them paid, for the rest of the effect
    /// ([`vellum_card::PaidAmount::CountersPaid`]).
    pub(crate) fn keep_counters_paid(&mut self, paid: L::Count) {
        self.registers.counters_paid = paid;
    }

    /// Keeps the X a player chose as they paid a cost with {X} in it, for the rest of the effect
    /// ([`vellum_card::Amount::X`], and see CR 107.3f).
    pub(crate) fn keep_paid_x(&mut self, x: L::Count) {
        self.registers.paid_x = Some(x);
    }
}
