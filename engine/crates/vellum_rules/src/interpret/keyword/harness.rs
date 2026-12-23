//! Harnessing a permanent ([CR 701.64]).
//!
//! Harnessed is a status of the permanent (`ObjectMarks::HARNESSED` in its `Memo::Marks`), which
//! ends as it leaves the battlefield and which no copy effect copies ([CR 701.64b]): "Harnessed is
//! neither an ability nor part of the permanent’s copiable values." The layers withhold its ∞
//! abilities until it has the status (`objects::designation`).
//!
//! [CR 701.64]: https://yawgatog.com/resources/magic-rules/#R70164
//! [CR 701.64b]: https://yawgatog.com/resources/magic-rules/#R70164b

use vellum_card::Objects;
use vellum_kernel::memos::ObjectMarks;

use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Impact;

/// [`KeywordEffect::Harness`](vellum_card::KeywordEffect::Harness) ([CR 701.64a]): "If this
/// permanent isn’t harnessed, it becomes harnessed." A source that has left the battlefield is
/// not affected. The outcome is the permanent, if it became harnessed.
///
/// [CR 701.64a]: https://yawgatog.com/resources/magic-rules/#R70164a
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let mut permanents = run.permanents(Objects::This);
    let game = run.game();
    let mut became = Bitboard::EMPTY;
    while let Some(permanent) = game.state.next_permanent(&mut permanents) {
        let slot = permanent.slot();
        if !game.state.marks(slot).contains(ObjectMarks::HARNESSED) {
            game.state.mark(slot, ObjectMarks::HARNESSED)?;
            became.insert(slot);
        }
    }
    if !became.is_empty() {
        layers::refresh(game.state, game.table, game.sink)?;
        super::note_affected(run, became, Some(Impact::Helpful));
    }
    Ok(Outcome::acted_on(run.state(), became))
}
