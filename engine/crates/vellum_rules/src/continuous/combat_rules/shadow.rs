//! Creatures that can block creatures with shadow "as though they didn't have shadow"
//! ([`vellum_card::Governed::BlocksShadow`]) or "as though this creature had shadow"
//! ([`vellum_card::Governed::BlocksAsThoughShadow`]), read as blockers are declared (see [CR 509.1b]).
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
use vellum_card::Governed;

/// Whether shadow lets `blocker` block an attacker that has shadow or not, as `attacker_has` and
/// `blocker_has` say (see CR 702.28b), with what lets it block creatures with shadow read only for
/// an attacker with it.
///
/// "As though they didn't have shadow" has the creature block as one without shadow would block a
/// creature without it, so one that has shadow itself can't. "As though this creature had shadow"
/// has it block as one with shadow would.
#[inline]
pub fn shadow_lets_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (attacker_has, blocker_has): (bool, bool),
    blocker: L::Slot,
) -> bool {
    if !attacker_has {
        return !blocker_has;
    }
    let of_kind = t.rules_of(RuleKind::BlocksShadow);
    if of_kind.is_empty() {
        return blocker_has;
    }
    permitted(s, t, blocker_has, blocker, of_kind)
}

#[cold]
#[inline(never)]
fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker_has: bool,
    blocker: L::Slot,
    of_kind: Rules,
) -> bool {
    let says = |as_though: fn(&Governed) -> bool| {
        any_rule_in_force(s, t, blocker, of_kind, &mut |id, _, _| {
            as_though(&t.rule(id).what)
        })
    };
    says(|what| matches!(what, Governed::BlocksAsThoughShadow(_)))
        || blocker_has != says(|what| matches!(what, Governed::BlocksShadow(_)))
}
