//! The permanents whose hexproof stops nothing and whose ward abilities don't trigger, as
//! "Creatures your opponents control can be the targets of spells and abilities as though they
//! didn't have hexproof. Ward abilities of those creatures don't trigger." says.
//!
//! Implements: none. Reads rule changes about hexproof (see CR 702.11) and ward (see CR 702.21).

use vellum_card::{Governed, Objects, Words};

use super::makers;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether `you` may target the permanent in `slot` as though it didn't have hexproof, for a
/// spell or ability you control (see [CR 609.4]): "Some effects state that a player may do
/// something "as though" some condition were true or a creature can do something "as though" some
/// condition were true. This applies only to the stated effect." It covers every "hexproof from"
/// too (see [CR 702.11d]), and neither shroud nor protection. One test while no card of the game
/// says it.
///
/// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
/// [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
#[inline]
pub(crate) fn ignores_hexproof<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
) -> bool {
    ignores_opponents_permanent(s, t, slot, you)
        || (!t.rules_of(RuleKind::IgnoresHexproof).is_empty()
            && said_of(s, t, RuleKind::IgnoresHexproof, slot, Some(you)))
}

/// Whether `you` may target the permanent in `slot` as though it didn't have shroud, for a spell or
/// ability you control (see CR 609.4), because a resolved effect says so of that permanent and names
/// you ([`Governed::IgnoreShroud`]). It covers neither hexproof nor protection. One test while no
/// card of the game says it.
#[inline]
pub(crate) fn ignores_shroud<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::IgnoresShroud);
    !of_kind.is_empty()
        && (s.object_rule_numbers(s.object_ref(slot), of_kind))
            .any(|seat| usize::try_from(seat).is_ok_and(|seat| seat == you.index()))
}

/// Whether `you` may target the permanent in `slot`, which an opponent controls, as though it
/// didn't have hexproof, because a rule change for you says so of all their permanents
/// ([`Governed::IgnoreOpponentHexproof`]) or of those a filter accepts
/// ([`Governed::IgnoreOpponentHexproofFor`]). The filter is read each time targets are chosen or
/// checked (see [CR 608.2b]): "If the spell or ability specifies targets, it checks whether the
/// targets are still legal." One test while no card of the game says it.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[inline]
fn ignores_opponents_permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::IgnoresOpponentHexproof);
    !of_kind.is_empty() && bypassed_for(s, t, of_kind, slot, you)
}

#[cold]
#[inline(never)]
fn bypassed_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of_kind: super::Rules,
    slot: L::Slot,
    you: Seat,
) -> bool {
    s.rules_for(you).common(of_kind).iter().any(|id| {
        if let Governed::IgnoreOpponentHexproofFor(filter) = t.rule(id).what {
            // Only a resolved effect says it, whose filter has no text to change.
            filter.matches(s, t, slot, you, &Words::NONE)
        } else {
            true
        }
    })
}

/// Whether `you` may target opponents with hexproof as though they didn't have hexproof (see
/// [CR 702.11], see [CR 609.4]), including hexproof from a color, without bypassing shroud or
/// protection. One test while no card of the game says it.
///
/// [CR 702.11]: https://yawgatog.com/resources/magic-rules/#R70211
#[inline]
pub(crate) fn ignores_opponent_hexproof<L: Layout>(s: &State<L>, t: &GameTable, you: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::IgnoresOpponentHexproof);
    !of_kind.is_empty() && has_opponent_hexproof_bypass(s, of_kind, you)
}

#[cold]
#[inline(never)]
fn has_opponent_hexproof_bypass<L: Layout>(s: &State<L>, of_kind: super::Rules, you: Seat) -> bool {
    !s.rules_for(you).common(of_kind).is_empty()
}

/// Whether the ward abilities of the permanent in `slot` don't trigger, whoever controls the
/// spell or ability that targets it. One test while no card of the game says it.
#[inline]
pub fn ward_never_triggers<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !t.rules_of(RuleKind::WardNeverTriggers).is_empty()
        && said_of(s, t, RuleKind::WardNeverTriggers, slot, None)
}

/// Whether a permanent, of those `by` controls if it is a player, makes a rule change of `kind`
/// about the permanent in `slot`. The filter is read for the maker's controller, through the
/// words of its text.
#[cold]
#[inline(never)]
fn said_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
    slot: L::Slot,
    by: Option<Seat>,
) -> bool {
    makers(s, t, kind).any(|(maker, id, controller)| {
        let (Governed::IgnoreHexproof(Objects::All { filter, .. })
        | Governed::TriggerWard(Objects::All { filter, .. })) = t.rule(id).what
        else {
            unreachable!("a rule change about the hexproof or the ward of permanents");
        };
        by.is_none_or(|by| by == controller)
            && filter.matches(s, t, slot, controller, &s.words_of(maker))
    })
}
