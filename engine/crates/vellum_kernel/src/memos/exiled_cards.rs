//! What a card asks of the cards exiled with an object by name and by order: "a land with the same
//! name as the exiled card" and "the last creature card exiled with it".
//!
//! Implements: none. Reads the links that [`super::Link`] keeps.

use super::{Kinds, Memo};
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether the object in `slot` has a name in common with a card exiled with the object in
    /// `source` (see CR 201.2a and see CR 607.2a).
    #[cold]
    #[inline(never)]
    pub fn named_as_exiled_with(&self, t: &GameTable, slot: L::Slot, source: L::Slot) -> bool {
        let names = self.names_of(t, slot);
        self.exiled_with(t, self.object_ref(source))
            .any(|card| crate::filter::same_name(names, self.names_of(t, card)))
    }

    /// The one of `cards`, cards in exile, that was linked to the object that exiled it last.
    #[cold]
    #[inline(never)]
    pub(crate) fn last_linked(&self, cards: Bitboard<L::Slot>) -> Option<L::Slot> {
        let kinds = Kinds::EXILED_WITH | Kinds::EXILED_UNTIL;
        (self.memos.of(kinds).iter().rev())
            .find(|e| {
                cards.contains(e.slot)
                    && matches!(e.memo, Memo::ExiledWith(_) | Memo::ExiledUntil(_))
            })
            .map(|e| e.slot)
    }
}
