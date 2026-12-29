//! The costs paid for a permanent's spell, as an intervening "if" asks of them.
//!
//! Implements: none. The trigger module declares the rules on intervening conditions.

use crate::card::{CastingKind, CastingKinds, Castings, FaceAbility};
use crate::layout::Layout;
use crate::state::{AbilityRef, ObjectRef, PendingTrigger, State, TriggeredAbility};
use crate::table::GameTable;

/// Whether a cost of `kind` was paid for a permanent's spell, for an ability of the permanent. The
/// permanent remembers it from the moment it enters and never otherwise while it stays. Once it has
/// left, its last-known row says it, in a game with an ability that asks as it resolves (see
/// [CR 608.2h]): "the effect uses the object's last known information." Without a row, only an
/// intervening "if" asks (see CR 603.4), and the ability triggered only if the cost was paid.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(crate) fn entered_with<L: Layout>(
    s: &State<L>,
    tr: &PendingTrigger<L>,
    kind: CastingKind,
) -> bool {
    // Each granted offspring ability is attached only for a paid granted offspring instance
    // (see CR 702.175b), independent of whether a printed offspring cost was paid.
    if kind == CastingKind::Offspring
        && matches!(tr.of.ability.face_ability(), Some(FaceAbility::Grant(_)))
    {
        return true;
    }
    match tr.of.source {
        Some(r) if s.is_current(r) => s.paid(r.slot, kind),
        Some(r) => s.last_known(r).is_none_or(|row| row.paid(kind)),
        None => true,
    }
}

/// Reads the source spell's paid costs for the intervening condition (see [CR 603.4]).
/// The trigger retains the costs in case the spell leaves the stack before the trigger
/// resolves (see [CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face the source spell was cast as"
)]
pub(super) fn paid_kinds<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    costs: Castings,
) -> Option<CastingKinds> {
    let face = t.def(of.card).face(of.face);
    // With neither printed options nor a granted cost, no condition can read a paid cost.
    if face.casting.is_empty() && costs.is_empty() {
        return None;
    }
    Some(costs.kinds(face, t.keyed_grants()))
}

/// Whether `spell`, just cast with `costs`, was cast using teamwork (see [CR 702.194b]): "Such
/// phrases refer to whether the player who cast the spell declared the intention to pay the
/// spell’s teamwork cost as they cast that spell." Read from the options of the face it was cast as.
///
/// [CR 702.194b]: https://yawgatog.com/resources/magic-rules/#R702194b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face the spell was cast as"
)]
pub(super) fn used_teamwork<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: ObjectRef<L>,
    costs: Castings,
) -> bool {
    costs
        .kinds(s.definition(spell.slot).face(t), t.keyed_grants())
        .contains(CastingKind::Teamwork)
}
