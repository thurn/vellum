//! The Auras whose umbra armor would replace the destruction of what they enchant.
//!
//! Implements: none. The destruction module declares umbra armor (CR 702.89).

use super::{maker_of, object_rules, own_condition_holds};
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game has umbra armor: one empty-set test, all that a game without
/// one asks of a destruction.
#[inline]
pub(crate) fn has_umbra_armor(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::UmbraArmor).is_empty()
}

/// The Auras attached to the permanent in `host` that have umbra armor now, with the ability's
/// condition ([`RuleKind::UmbraArmor`]). An Aura that lost its abilities has none.
#[cold]
#[inline(never)]
pub(crate) fn umbra_armors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    host: L::Slot,
) -> Bitboard<L::Slot> {
    let of_kind = t.rules_of(RuleKind::UmbraArmor);
    (s.battlefield().iter().copied())
        .filter(|&aura| s.object(aura).attached_to() == Some(host))
        .filter(|&aura| {
            object_rules(s, t, aura).common(of_kind).iter().any(|id| {
                (!s.any_abilities_lost() || maker_of(s, t, aura, id).is_some())
                    && own_condition_holds(s, t, aura, id)
            })
        })
        .collect()
}
