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
use crate::continuous::rule_change::cant_become_suspected;
use crate::continuous::{self, layers};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Duration, LayerChange, State};
use crate::table::GameTable;

/// Whether an instruction to suspect the permanent in `slot` would change it: it isn't suspected
/// already (see CR 701.60d), and nothing says that it can't become so.
fn can_become_suspected<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !s.marks(slot).contains(ObjectMarks::SUSPECTED) && !cant_become_suspected(s, t, slot)
}

/// Those of `permanents` that suspecting them would change, or with `suspecting` false, that
/// making them no longer suspected would. "You may suspect it" asks nothing without one (see
/// CR 608.2d).
pub(in crate::interpret) fn changing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Bitboard<L::Slot>,
    suspecting: bool,
) -> Bitboard<L::Slot> {
    let game = run.game();
    let (s, t) = (&*game.state, game.table);
    permanents.filter(|slot| {
        if suspecting {
            can_become_suspected(s, t, slot)
        } else {
            s.marks(slot).contains(ObjectMarks::SUSPECTED)
        }
    })
}

/// [`KeywordEffect::Suspect`](vellum_card::KeywordEffect::Suspect): each of the permanents
/// `objects` names becomes suspected, and has menace and "This creature can’t block" for as long
/// as it is ([CR 701.60c]). One that is suspected already is not affected ([CR 701.60d]): "A
/// suspected permanent can’t become suspected again." Nor is one that an ability says can't become
/// suspected ([`cant_become_suspected`]). The outcome is those that became suspected.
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
        if can_become_suspected(game.state, game.table, slot) {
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
            Duration::WhileSuspected,
        )?;
        super::note_affected(run, became, None);
    }
    Ok(Outcome::acted_on(run.state(), became))
}

/// [`KeywordEffect::Unsuspect`](vellum_card::KeywordEffect::Unsuspect): each of the permanents
/// `objects` names is no longer suspected, and loses what it had for as long as it was
/// ([CR 701.60a]): "That creature becomes suspected until it leaves the battlefield or until a spell
/// or ability causes it to no longer be suspected." The outcome is those that stopped being
/// suspected, which "if you do" reads.
///
/// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
pub(super) fn end<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    let game = run.game();
    let ended = game.state.end_suspected(permanents.slots());
    if !ended.is_empty() {
        layers::refresh(game.state, game.table, game.sink)?;
        crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
        super::note_affected(run, ended, None);
    }
    Ok(Outcome::acted_on(run.state(), ended))
}
