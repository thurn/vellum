//! "For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that creature
//! at the beginning of the next end step" ([`vellum_card::KeywordEffect::DelayForCountersPut`]).
//!
//! Implements: none. The parent module declares the rules of delayed triggers (CR 603.7).

use vellum_card::CounterKind;
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::AbilityIx;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::ObjectRef;
use crate::table::Capability;

/// The counters of one kind on each target of a distribution, as they were before it.
pub(crate) type Before<L> = Vec<(ObjectRef<L>, <L as Layout>::Count)>;

/// How many counters of `kind` each of `targets` has before some are distributed among them. None
/// in a game where nothing asks how many each got.
#[inline]
pub(crate) fn before<L: Layout>(
    run: &Run<'_, '_, L>,
    kind: CounterKind,
    targets: impl Iterator<Item = ObjectRef<L>>,
) -> Option<Before<L>> {
    let count = |object: ObjectRef<L>| (object, run.state().counters_of(object.slot, kind));
    run.scene()
        .t
        .can(Capability::NotesCountersPut)
        .then(|| targets.map(count).collect())
}

/// Notes how many counters of `kind` were really put on each target since `before`, for
/// [`instruction`]: more than its share where a replacement effect adds some (see CR 122.6), and
/// none where it can't get any.
#[cold]
#[inline(never)]
pub(crate) fn note<L: Layout>(run: &mut Run<'_, '_, L>, kind: CounterKind, before: Before<L>) {
    let s = run.state();
    let put = (before.into_iter())
        .filter(|&(object, _)| s.is_current(object))
        .map(|(object, had)| (object, s.counters_of(object.slot, kind) - had))
        .filter(|(_, put)| !put.is_zero())
        .collect();
    run.note_counters_put(put);
}

/// Creates the delayed ability at `ability` once for each permanent that got counters in the
/// distribution just before, carrying the permanent and how many it got. The number is settled
/// now, and the ability is about that object alone (see [CR 603.7c]): "A delayed triggered ability
/// that refers to a particular object still affects it even if the object changes
/// characteristics." The outcome is that of the distribution.
///
/// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
) -> Result<Outcome<L>, Full> {
    let put = run.scene().registers.counters_put.clone();
    for (object, count) in put {
        let (game, resolution) = run.resolving();
        let of = super::source(resolution, ability);
        let carried = Bitboard::single(object.slot);
        (game.state).delay_trigger(game.sink, of, count, carried, None)?;
    }
    Ok(run.outcome())
}
