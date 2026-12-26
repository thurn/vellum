//! "If a Pirate was exiled this way", "if a land was destroyed this way": what permanents an
//! instruction moved were.
//!
//! Implements: none. The rule is CR 608.2h, see `scene`.

use super::Scene;
use crate::layout::Layout;
use crate::state::ObjectRef;
use vellum_card::Filter;

impl<L: Layout> Scene<'_, L> {
    /// Whether any permanent of `refs` passed `filter` as it last existed (see CR 608.2h):
    /// "the effect uses the object's last known information."
    pub(super) fn any_was(&self, refs: &[ObjectRef<L>], filter: Filter) -> bool {
        refs.iter().any(|&object| {
            (self.s.last_known(object)).is_some_and(|row| self.was_kind(row, filter))
        })
    }
}
