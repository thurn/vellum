//! Creatures that can block creatures with shadow "as though they didn't have shadow"
//! ([`vellum_card::Governed::BlocksShadow`]), read as blockers are declared (see [CR 509.1b]).
//! The attacker keeps shadow for everything else. A game whose cards say none asks one test of its
//! table.
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads the permission for the declaration of blockers.

use super::any_rule_in_force;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether `blocker` can block creatures with shadow as though they didn't have it: it, an Aura or
/// Equipment attached to it, or another permanent says so. If it has shadow itself, it then can't
/// block them, as it can't block any creature without shadow (see CR 702.28b).
#[inline]
pub fn blocks_shadow<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::BlocksShadow);
    !of_kind.is_empty() && in_force(s, t, blocker, of_kind)
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot, of_kind: Rules) -> bool {
    any_rule_in_force(s, t, blocker, of_kind, &mut |_, _, _| true)
}
