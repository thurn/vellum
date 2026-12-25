//! The creatures that can't become suspected, as "Enchanted creature ... can't become suspected."
//! says.
//!
//! Implements: none. The suspect module implements suspecting (see CR 701.60).

use super::sacrifice::says_of_itself;
use crate::continuous::combat_rules::attached_ban;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether an ability of the permanent in `slot`, or of what is attached to it, says that it can't
/// become suspected (see [CR 101.2]): "When a rule or effect allows or directs something to happen,
/// and another effect states that it can’t happen, the “can’t” effect takes precedence." One test
/// while no card of the game says it. A permanent that is suspected already stays so.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_become_suspected<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBecomeSuspected);
    !of_kind.is_empty()
        && (says_of_itself(s, t, slot, of_kind) || attached_ban(s, t, slot, of_kind))
}
