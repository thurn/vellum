//! Targets a spell has only if a cost was paid as it was cast ([`TargetSpec::if_paid`]), as
//! Probe's "If this spell was kicked, target player discards two cards" says. Unpaid, no player
//! is asked for one, and the spell can be cast with no legal choice for it.
//!
//! Implements: CR 702.33g

use vellum_card::{CastingKind, TargetSpec};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::Itself;

/// Whether `spec` is a target of the spell or ability at all: every spec is, except one that
/// asks for a cost the spell was not cast with ([CR 702.33g]): "If part of a spell's ability has
/// its effect only if that spell was kicked, and that part of the ability includes any targets,
/// the spell's controller chooses those targets only if that spell was kicked. Otherwise, the
/// spell is cast as if it did not have those targets."
///
/// [CR 702.33g]: https://yawgatog.com/resources/magic-rules/#R70233g
#[inline]
pub(in crate::casting) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    itself: impl FnOnce() -> Itself<L>,
) -> bool {
    spec.if_paid.is_none_or(|kind| paid(s, t, kind, itself()))
}

/// How many targets must be chosen for `spec` with `x` announced ([`TargetSpec::required_at`]):
/// none for a spec that is not a target of this spell ([`applies`]).
#[inline]
pub(in crate::casting) fn required<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    itself: Itself<L>,
    x: u64,
) -> u64 {
    if applies(s, t, spec, || itself) {
        spec.required_at(x)
    } else {
        0
    }
}

/// Whether the spell `itself` is or was cast with a cost of this kind.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face the spell is cast as"
)]
fn paid<L: Layout>(s: &State<L>, t: &GameTable, kind: CastingKind, itself: Itself<L>) -> bool {
    let (Some(slot), Some((face, costs))) = (itself.spell, itself.cast) else {
        return false;
    };
    let face = s.copiable(slot).turned(t, face).face(t);
    costs.kinds(face, t.keyed_grants()).contains(kind)
}
