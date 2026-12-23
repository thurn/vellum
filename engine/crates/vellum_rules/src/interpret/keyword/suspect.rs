//! Suspecting creatures ([CR 701.60]).
//!
//! Suspected is a status of the permanent (`ObjectMarks::SUSPECTED` in its `Memo::Marks`), which
//! ends as it leaves the battlefield and which no copy effect copies ([CR 701.60b]): "Suspected is
//! neither an ability nor part of the permanent’s copiable values." What it has while it is
//! suspected is a layer 6 effect that begins with the status, so an effect that takes all its
//! abilities away later takes those too, and leaves it suspected.
//!
//! [CR 701.60]: https://yawgatog.com/resources/magic-rules/#R70160
//! [CR 701.60b]: https://yawgatog.com/resources/magic-rules/#R70160b

use vellum_card::{Objects, SUSPECTED_KEYWORDS};
use vellum_kernel::memos::ObjectMarks;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Duration, LayerChange};

/// [`KeywordEffect::Suspect`](vellum_card::KeywordEffect::Suspect): each of the permanents
/// `objects` names becomes suspected, and has menace and "This creature can’t block" for as long
/// as it is ([CR 701.60c]). One that is suspected already is not affected ([CR 701.60d]): "A
/// suspected permanent can’t become suspected again." The outcome is those that became suspected.
///
/// [CR 701.60c]: https://yawgatog.com/resources/magic-rules/#R70160c
/// [CR 701.60d]: https://yawgatog.com/resources/magic-rules/#R70160d
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut permanents = run.permanents(objects);
    let game = run.game();
    let mut became = Bitboard::EMPTY;
    while let Some(permanent) = game.state.next_permanent(&mut permanents) {
        let slot = permanent.slot();
        if !game.state.marks(slot).contains(ObjectMarks::SUSPECTED) {
            game.state.mark(slot, ObjectMarks::SUSPECTED)?;
            became.insert(slot);
        }
    }
    if !became.is_empty() {
        let permanents = game.state.permanents_in(became);
        let (game, resolution) = run.resolving();
        continuous::start_on_set(
            game,
            resolution,
            permanents,
            &[LayerChange::AddKeywords(SUSPECTED_KEYWORDS)],
            Duration::Indefinite,
        )?;
        super::note_affected(run, became, None);
    }
    Ok(Outcome::acted_on(run.state(), became))
}
