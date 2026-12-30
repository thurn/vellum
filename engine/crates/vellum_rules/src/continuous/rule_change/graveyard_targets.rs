//! The rule changes that keep cards in graveyards, or players and permanents, from being targeted.
//!
//! Implements: none. Filters targets under the rules that `casting::targets` declares.

use super::{GameTable, Layout, RuleKind, Rules, Seat, State};
use crate::bitboard::Bitboard;
use crate::state::Zone;

/// The cards in graveyards that a spell or ability of `you` may target: all of them, or none while
/// "Cards in graveyards can't be the targets of spells or abilities." applies to `you` (see
/// [CR 101.2]): "When a rule or effect allows or directs something to happen, and another effect
/// states that it can't happen, the "can't" effect takes precedence." A target chosen before the
/// rule was in force is checked here again as its spell or ability resolves (see CR 608.2b). One
/// test in a game whose cards have no such rule.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn targetable_in_graveyards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    you: Seat,
) -> Bitboard<L::Slot> {
    let of_kind = t.rules_of(RuleKind::CantTargetGraveyardCards);
    if !of_kind.is_empty() && stopped(s, of_kind, you) {
        return Bitboard::EMPTY;
    }
    s.in_zone(Zone::Graveyard)
}

/// Whether one of the rules `of_kind` applies to `you` now.
#[cold]
#[inline(never)]
fn stopped<L: Layout>(s: &State<L>, of_kind: Rules, you: Seat) -> bool {
    !s.rules_for(you).common(of_kind).is_empty()
}

/// Whether "players and permanents can't be the targets of spells or activated abilities" applies to
/// what `you` control ([`vellum_card::Governed::TargetWithSpellsOrActivated`], see CR 101.2 at
/// [`targetable_in_graveyards`]). The caller leaves out triggered abilities, which it does not stop.
/// Targets are chosen, changed and checked again through this, so a spell with such a target already
/// finds it illegal (see CR 608.2b). One test in a game whose cards have no such rule.
#[inline]
pub(crate) fn cant_target_on_battlefield<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    you: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantTargetWithSpellsOrActivated);
    !of_kind.is_empty() && stopped(s, of_kind, you)
}
