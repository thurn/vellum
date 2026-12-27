//! A spell that no mana can be spent to cast.
//!
//! Implements: none. Applies the parent module's rules on paying a cost.

use crate::layout::Layout;
use crate::state::StackEntry;
use crate::table::{Capability, GameTable};

/// A spell's own spending prohibition applies while it is being cast. See [CR 101.2]:
/// "When a rule or effect allows or directs something to happen, and another effect states
/// that it can’t happen, the “can’t” effect takes precedence."
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn forbids_mana<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::CantSpendMana)
        && entry.spell().is_some()
        && t.def(entry.card()).face(entry.face()).cant_spend_mana()
}

#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn hit_spending_prohibition<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) {
    for ability in t.def(entry.card()).face(entry.face()).abilities {
        if ability.forbids_spending_mana() {
            crate::coverage::hit(ability);
        }
    }
}
