//! "Note the type of mana spent to pay this activation cost."
//!
//! Implements: none. Moves what the activation recorded of its mana onto the source permanent.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// [`KeywordEffect::NoteManaSpent`](vellum_card::KeywordEffect::NoteManaSpent): the source keeps
/// the types of mana that the resolving ability's stack entry recorded as its cost was paid
/// (`StackEntry::activation_spent`). With no mana spent, as for a copy of the ability or a cost
/// reduced to nothing, the last note stays.
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let types = run.resolution().entry.activation_spent();
    let source = run.scene().source();
    if types == 0 {
        return Ok(Outcome::NOTHING);
    }
    if let Some(source) = source {
        run.game().state.note_mana(source, types)?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}
