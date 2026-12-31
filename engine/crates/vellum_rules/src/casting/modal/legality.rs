//! Which modes of a modal spell or ability have the targets they need.
//!
//! Implements: none. Its parent offers the modes this finds (see CR 700.2a).

use vellum_card::Modal;

use crate::casting::targets::{Itself, distinct, enough_candidates, paid, printed_on, x::reads_x};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

/// See CR 700.2a: "If one of the modes would be illegal (due to an inability to choose legal
/// targets, for example), that mode can't be chosen." `source` is the source of a modal
/// ability, which a mode's "another target" can't choose.
#[cold]
#[inline(never)]
pub(in crate::casting) fn legal_modes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    player: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
) -> u8 {
    modes_with(s, t, modal, player, itself, x, source, false)
}

/// [`legal_modes`], where with `any_x` X is not announced yet: a target that X counts or is
/// compared with is passed over, since whether there is one depends on the X. So is every target of
/// a spell that a permanent has protection from with some X only.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn modes_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    player: Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
    any_x: bool,
) -> u8 {
    let protected = any_x && reads_x(s, t, &itself);
    modal
        .modes
        .iter()
        .enumerate()
        .fold(0, |legal, (index, mode)| {
            let available = mode.targets.iter().all(|spec| {
                any_x && (protected || spec.filled_by_x())
                    || paid::required(s, t, spec, itself, x) == 0
                    || enough_candidates(s, t, spec, player, itself, x, source, &|| {
                        printed_on(s, itself, source)
                    })
            }) && (protected
                || distinct::linked(mode.targets).is_none_or(|n| {
                    let words = printed_on(s, itself, source);
                    distinct::fillable(s, t, mode.targets, n, player, itself, x, source, words)
                }));
            if available {
                legal | (1 << index)
            } else {
                legal
            }
        })
}
