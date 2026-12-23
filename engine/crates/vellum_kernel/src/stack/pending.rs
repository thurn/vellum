//! The triggered abilities that wait to be put on the stack.
//! Implements: none. Stores them for the rules that order them (see CR 603.3b).

use super::{AbilityRef, TriggerInfo, TriggeredAbility};
use crate::bitboard::Bitboard;
use crate::layout::{Layout, Small};
use crate::object::ObjectRef;
use crate::stacks::TriggerBatch;

/// An ability that has triggered and waits to be put on the stack.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PendingTrigger<L: Layout = Small> {
    /// The ability, among the face's own or, for one a copy exception gives, its grants.
    pub of: AbilityRef<L, TriggeredAbility>,
    pub info: TriggerInfo<L>,
    /// The captured wording of a granted ability as it triggered, if it had one.
    /// Uses the same indices as [`StackEntry::words`].
    pub words: Option<u8>,
    pub batch: L::Batch,
}

impl<L: Layout> std::hash::Hash for PendingTrigger<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.of.hash(h);
        self.info.hash(h);
        if let Some(words) = self.words {
            words.hash(h);
        }
        self.batch.hash_if_batched(h);
    }
}

impl<L: Layout> PendingTrigger<L> {
    /// Its source and the object its event names.
    #[inline]
    pub fn object_references(&self) -> impl Iterator<Item = ObjectRef<L>> {
        [self.of.source, self.info.object].into_iter().flatten()
    }

    /// The slots it names ([`State::named`]): its source and the object it triggered on.
    #[inline]
    pub(crate) fn names(&self) -> Bitboard<L::Slot> {
        self.object_references().map(|r| r.slot).collect()
    }
}
