//! The counters that have left permanents in a removal whose player is still picking them, which
//! abilities hear of as one removal from each permanent once the player is done.
//!
//! Implements: none. The rules' counter module removes the counters.

use vellum_card::CounterKind;

use super::Memo;
use crate::counters::StoredKind;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue, UnsignedNumber as _};
use crate::state::{ObjectRef, State};

impl<L: Layout> State<L> {
    /// Adds `count` counters of `counter` to those that have left the permanent in `slot` in the
    /// removal being picked ([`Memo::CountersLeaving`]).
    #[cold]
    #[inline(never)]
    pub fn hold_removed_counters(
        &mut self,
        slot: L::Slot,
        counter: CounterKind,
        count: L::Count,
    ) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::CountersLeaving(kind, had) = e.memo
                && kind.get() == counter
            {
                let total = (had.to_u64().checked_add(count.to_u64()))
                    .and_then(L::Count::try_from_u64)
                    .ok_or_else(Full::here)?;
                e.memo = Memo::CountersLeaving(kind, total);
                return Ok(());
            }
        }
        self.remember(
            slot,
            Memo::CountersLeaving(StoredKind::new(counter)?, count),
        )
    }

    /// Forgets one removal held by [`State::hold_removed_counters`], the earliest, and returns
    /// the permanent, the kind and how many left it. `None` once none is held.
    #[cold]
    #[inline(never)]
    pub fn take_held_removal(&mut self) -> Option<(ObjectRef<L>, CounterKind, L::Count)> {
        let (slot, held) = (self.memos.entries.as_slice().iter())
            .find(|e| matches!(e.memo, Memo::CountersLeaving(..)))
            .map(|e| (e.slot, e.memo))?;
        let done = self.memos.end(|e| !(e.slot == slot && e.memo == held));
        self.settle_ended(done);
        let Memo::CountersLeaving(kind, count) = held else {
            return None;
        };
        Some((self.object_ref(slot), kind.get(), count))
    }
}
