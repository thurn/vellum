//! Which permanents were tapped this turn to pay for an object's activated abilities
//! ([`vellum_card::Filter::TappedToPayForThis`]).
//!
//! Implements: none. Notes what the rules of paying costs (see CR 601.2h) tap.

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{LinkKind, Memo, ObjectRef, StackItem, State};
use crate::table::{Capability, GameTable};

/// Notes that the permanent in `by`, chosen for the cost of the activated ability on top of the
/// stack, was tapped to pay for it. Nothing for a spell's cost. A game with no card that asks pays
/// one test.
#[inline]
pub(in crate::casting) fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    by: L::Slot,
) -> Result<(), Full> {
    if t.can(Capability::ReadsTappedToPay)
        && let Some(entry) = s.stack().last()
        && matches!(entry.item, StackItem::Activated { .. })
        && let Some(source) = entry.object()
    {
        remember(s, source, by)?;
    }
    Ok(())
}

/// [`note`] of a mana ability of `source`, which never goes on the stack (see CR 605.3b).
#[inline]
pub(crate) fn note_for_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    by: L::Slot,
) -> Result<(), Full> {
    if t.can(Capability::ReadsTappedToPay) {
        remember(s, source, by)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn remember<L: Layout>(s: &mut State<L>, source: ObjectRef<L>, by: L::Slot) -> Result<(), Full> {
    if s.permanent_at(by).is_some() && !s.linked(LinkKind::TappedToPay, source).contains(by) {
        s.remember(by, Memo::linked(LinkKind::TappedToPay, source))?;
    }
    Ok(())
}
