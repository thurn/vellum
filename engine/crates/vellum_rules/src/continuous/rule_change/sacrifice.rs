//! The permanents that can't be sacrificed, as "This token can't be sacrificed." says, and those
//! that can't be turned face up.
//!
//! Implements: none. The sacrifice module declares sacrifice (see CR 701.21).

use super::{maker_of, object_rules, own_condition_holds};
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether an ability of the permanent in `slot` says that it can't be sacrificed (see
/// [CR 101.2]): "When a rule or effect allows or directs something to happen, and another effect
/// states that it can't happen, the "can't" effect takes precedence." So no effect sacrifices
/// it or offers it for a sacrifice, and a cost that sacrifices it can't be paid. One test while
/// no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_be_sacrificed<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBeSacrificed);
    !of_kind.is_empty() && banned(s, t, slot, of_kind)
}

/// Those of `objects` that can be sacrificed as far as their own abilities say
/// ([`cant_be_sacrificed`]).
#[inline]
pub(crate) fn sacrificable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let of_kind = t.rules_of(RuleKind::CantBeSacrificed);
    if of_kind.is_empty() {
        objects
    } else {
        objects.filter(|slot| !banned(s, t, slot, of_kind))
    }
}

/// [`cant_be_sacrificed`] in a game whose cards can say it. A permanent that has lost the
/// ability may be sacrificed.
#[cold]
#[inline(never)]
fn banned<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, of_kind: Rules) -> bool {
    s.object(slot).on_battlefield()
        && object_rules(s, t, slot).common(of_kind).iter().any(|id| {
            (!s.any_abilities_lost() || maker_of(s, t, slot, id).is_some())
                && own_condition_holds(s, t, slot, id)
        })
}

/// Whether the face-down permanent in `slot` can't be turned face up, as an Aura on it says (see
/// [CR 101.2]): "When a rule or effect allows or directs something to happen, and another effect
/// states that it can't happen, the "can't" effect takes precedence." One test while no card of
/// the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_turn_face_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantTurnFaceUp);
    !of_kind.is_empty() && crate::continuous::combat_rules::attached_ban(s, t, slot, of_kind)
}
