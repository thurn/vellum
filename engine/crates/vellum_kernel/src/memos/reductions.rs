//! The permanents chosen for the two costs that reduce one spell, told apart.
//! Implements: none. The rules choose and sacrifice them (`casting::reduced`).

use super::{Kinds, Layout, Link, Memo, State};
use crate::object::ObjectRef;

impl<L: Layout> State<L> {
    /// The permanents chosen for the costs that reduce the cost of `spell`, the spell being cast
    /// ([`Memo::ReducedWith`]), in the order they were chosen: the first is the one for the first
    /// of its two such costs. The memo store keeps that order, in every storage layout.
    #[cold]
    #[inline(never)]
    pub fn reductions_in_order(&self, spell: ObjectRef<L>) -> [Option<L::Slot>; 2] {
        let target = Memo::ReducedWith(Link::to(spell));
        let mut chosen = (self.memos.of(Kinds::CONVOKED).iter())
            .filter(|e| e.memo == target)
            .map(|e| e.slot);
        [chosen.next(), chosen.next()]
    }
}
