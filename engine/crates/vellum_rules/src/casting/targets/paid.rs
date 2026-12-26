//! Targets a spell has only if a cost was paid as it was cast ([`TargetSpec::if_paid`]), or only
//! if it was not ([`TargetSpec::unless_paid`]), as "If this spell was kicked, target player
//! discards two cards" says. No player is asked for a target the spell does not have, and the
//! spell can be cast with no legal choice for it.
//!
//! Implements: CR 702.33g, CR 702.113b

use vellum_card::{CastingKinds, TargetSpec};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::Itself;

/// Whether `spec` is a target of the spell or ability at all: every spec is, except one that
/// asks for a cost the spell was not cast with, or for the lack of one it was cast with (see
/// CR 601.2c, alternative targets) ([CR 702.33g]): "If part of a spell's ability has
/// its effect only if that spell was kicked, and that part of the ability includes any targets,
/// the spell's controller chooses those targets only if that spell was kicked. Otherwise, the
/// spell is cast as if it did not have those targets."
///
///
/// A promised gift says the same (see CR 702.174m): "If part of a spell's ability has its
/// effect only if its gift was promised, and that part of the ability includes any targets,
/// the spell's controller chooses those targets only if the gift was promised."
///
/// [CR 702.113b](https://yawgatog.com/resources/magic-rules/#R702113b): "The controller of a
/// spell with awaken chooses the target of the awaken spell ability only if that player chose
/// to pay the spell’s awaken cost. Otherwise the spell is cast as if it didn’t have that target."
///
/// [CR 702.33g]: https://yawgatog.com/resources/magic-rules/#R70233g
#[inline]
pub(in crate::casting) fn applies<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    itself: impl FnOnce() -> Itself<L>,
) -> bool {
    if spec.if_paid.is_none() && spec.unless_paid.is_none() {
        return true;
    }
    spec.asked(kinds(s, t, itself()))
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

/// The kinds of the costs the spell `itself` is or was cast with, none for an ability.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face the spell is cast as"
)]
pub(in crate::casting) fn kinds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    itself: Itself<L>,
) -> CastingKinds {
    let (Some(slot), Some((face, costs))) = (itself.spell, itself.cast) else {
        return CastingKinds::NONE;
    };
    let face = s.copiable(slot).turned(t, face).face(t);
    costs.kinds(face, t.keyed_grants())
}
