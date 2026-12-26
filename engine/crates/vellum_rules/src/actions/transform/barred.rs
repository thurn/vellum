//! The permanents that can't transform, as "Enchanted creature can't ... transform." says.
//!
//! Implements: none. The parent module implements transforming (see CR 701.27).

use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::attached_ban;
use crate::continuous::rule_change::says_of_itself;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether an ability of the permanent in `slot`, or of what is attached to it, says that it can't
/// transform (see [CR 101.2]): "When a rule or effect allows or directs something to happen, and
/// another effect states that it can’t happen, the “can’t” effect takes precedence." One test
/// while no card of the game says it. It reads the abilities the permanents have now, so it is
/// asked before any permanent of the same event turns over.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_transform<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantTransform);
    !of_kind.is_empty()
        && (says_of_itself(s, t, slot, of_kind) || attached_ban(s, t, slot, of_kind))
}

/// Those of `objects` that nothing keeps from transforming ([`cant_transform`]).
#[inline]
pub(crate) fn free_to_transform<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if t.rules_of(RuleKind::CantTransform).is_empty() {
        objects
    } else {
        objects.filter(|slot| !cant_transform(s, t, slot))
    }
}
