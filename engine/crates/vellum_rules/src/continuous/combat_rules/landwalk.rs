//! Creatures that can block creatures with landwalk abilities "as though they didn't have those
//! abilities" ([`vellum_card::Governed::BlockDespiteLandwalk`]), read as blockers are declared (see
//! [CR 509.1b]). The attacker keeps its landwalk for everything else. A game whose cards say none
//! asks one test of its table.
//!
//! A landwalk of a kind of land with no keyword of its own, as nonbasic landwalk, is a
//! [`vellum_card::BlockedBy::DefendingPlayerControls`] of that land ([`is_landwalk`]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads the permission for the declaration of blockers.

use super::any_rule_in_force;
use crate::card::Types;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_card::Filter;

/// Whether `blocker` can block creatures with landwalk abilities as though they had none: it, an
/// Aura or Equipment attached to it, or another permanent says so.
#[inline]
pub(crate) fn blocks_despite_landwalk<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::BlocksDespiteLandwalk);
    !of_kind.is_empty() && in_force(s, t, blocker, of_kind)
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, blocker: L::Slot, of_kind: Rules) -> bool {
    any_rule_in_force(s, t, blocker, of_kind, &mut |_, _, _| true)
}

/// Whether "can't be blocked as long as defending player controls" a permanent `filter` accepts is
/// a landwalk ability: one that asks for a land (see [CR 702.14a]): "Landwalk is a generic term that
/// appears within an object's rules text as “[type]walk,” where [type] is usually a land type, but
/// it can also be the card type land plus any combination of land types, card types, and/or
/// supertypes."
///
/// [CR 702.14a]: https://yawgatog.com/resources/magic-rules/#R70214a
pub(in crate::continuous) fn is_landwalk(filter: &Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.iter().any(is_landwalk)
    } else {
        matches!(filter, Filter::Types(types) if *types == Types::LAND)
    }
}
