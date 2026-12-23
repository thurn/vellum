//! The mark of a permanent that has dealt damage, for "as long as it hasn't dealt damage yet".
//!
//! Implements: none. The damage module declares CR 120.

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use vellum_kernel::memos::ObjectMarks;

/// Marks the permanent `source` as having dealt damage
/// ([`vellum_card::Filter::HasDealtDamage`]), if it is still the permanent that deals it (see
/// CR 400.7: a permanent that left and returned is a new object). Out of line: only a game with
/// a card that asks comes here.
#[cold]
#[inline(never)]
pub(super) fn mark<L: Layout>(s: &mut State<L>, source: ObjectRef<L>) -> Result<(), Full> {
    if s.is_current(source)
        && s.object(source.slot).on_battlefield()
        && !s.marks(source.slot).contains(ObjectMarks::DEALT_DAMAGE)
    {
        s.mark(source.slot, ObjectMarks::DEALT_DAMAGE)?;
    }
    Ok(())
}
