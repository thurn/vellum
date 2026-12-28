//! The costs paid for a permanent's spell, as an intervening "if" asks of them.
//!
//! Implements: none. The trigger module declares the rules on intervening conditions.

use crate::card::{CastingKinds, Castings};
use crate::layout::Layout;
use crate::state::{AbilityRef, TriggeredAbility};
use crate::table::GameTable;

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
