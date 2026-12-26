//! A source that an instruction of its own ability meant to move, and did not.
//!
//! Implements: none. Keeps last-known information to objects that have left (CR 608.2h).

use super::Run;
use crate::layout::Layout;

impl<L: Layout> Run<'_, '_, L> {
    /// [`Run::remember`] keeps a row of a source that an instruction is about to move. One that
    /// stayed, being indestructible or regenerated, has no last-known information: "the effect
    /// uses the current information of that object if it's in the public zone it was expected
    /// to be in" (see CR 608.2h).
    pub(super) fn forget_source_that_stayed(&mut self) {
        let s = &mut *self.game.state;
        if let Some(source) = self.resolving.entry.source()
            && let Some(permanent) = s.permanent(source)
        {
            s.forget_current_sources(core::iter::once(permanent.slot()).collect());
        }
    }
}
