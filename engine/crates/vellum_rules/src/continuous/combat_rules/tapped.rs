//! Creatures that can block while tapped, "as though they were untapped"
//! ([`vellum_card::Governed::BlockThoughTapped`]), read as blockers are declared (see [CR
//! 509.1a]). A game whose cards say none asks one test of its table, and only of a tapped
//! creature.
//!
//! [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
//!
//! Implements: none. Reads the permission for the declaration of blockers.

use super::any_rule_in_force;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether a rule lets `blocker` block while it is tapped.
#[inline]
pub fn blocks_though_tapped<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::BlockThoughTapped);
    !of_kind.is_empty() && in_force(s, t, blocker, of_kind)
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot, of_kind: Rules) -> bool {
    any_rule_in_force(s, t, blocker, of_kind, &mut |_, _, _| true)
}
