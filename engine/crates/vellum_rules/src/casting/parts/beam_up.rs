//! The creatures that can pay the return of a beam me up cost.
//!
//! Implements: CR 702.196b

use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::attached_ban;
use crate::continuous::rule_change::says_of_itself;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Those of `creatures`, which their controller could otherwise return, that can be beamed up to
/// cast the card in `spell`: none that an ability of its own or of what is attached to it says
/// can't be ([`vellum_card::PermanentRule::CantBeBeamedUp`], [CR 702.196b]): "If a creature
/// can't be beamed up, its controller can't return it to its owner's hand to pay the portion of a
/// beam me up cost that requires them to return a creature they control to its owner's hand." With
/// `not_granter`, the one source of the beam me up that an effect gives the card can't be either,
/// where that effect says so ([`State::beam_me_up_from`]).
///
/// [CR 702.196b]: https://yawgatog.com/resources/magic-rules/#R702196b
#[cold]
#[inline(never)]
pub(super) fn able<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    not_granter: bool,
    mut creatures: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if not_granter
        && let Some(granter) = (s.beam_me_up_from(t, spell)).and_then(|given| given.excluded)
    {
        creatures.remove(granter);
    }
    let banned = t.rules_of(RuleKind::CantBeBeamedUp);
    if banned.is_empty() {
        return creatures;
    }
    creatures
        .filter(|slot| !says_of_itself(s, t, slot, banned) && !attached_ban(s, t, slot, banned))
}
