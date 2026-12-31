//! Creatures that can block creatures with landwalk abilities "as though they didn't have those
//! abilities" ([`vellum_card::Governed::BlockDespiteLandwalk`]), read as blockers are declared (see
//! [CR 509.1b]). The attacker keeps its landwalk for everything else. A game whose cards say none
//! asks one test of its table.
//!
//! "Creatures with mountainwalk can be blocked as though they didn't have mountainwalk"
//! ([`vellum_card::Governed::BlockDespite`]) is read of the attacker's keywords instead, for every
//! blocker ([`without_ignored_landwalk`]).
//!
//! A landwalk of a kind of land with no keyword of its own, as nonbasic landwalk, is a
//! [`vellum_card::BlockedBy::DefendingPlayerControls`] of that land ([`is_landwalk`]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads the permission for the declaration of blockers.

use super::super::rule_change::makers;
use super::any_rule_in_force;
use crate::card::{Keywords, Types};
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;
use vellum_card::{Filter, Governed};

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

/// `walks`, the keywords of an attacker, without the landwalk that every creature can block as
/// though the attacker didn't have it. A permanent names one through its text as it reads now, so a
/// text change changes which (see CR 612.1).
#[inline]
pub(crate) fn without_ignored_landwalk<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    walks: Keywords,
) -> Keywords {
    if t.rules_of(RuleKind::LandwalkIgnored).is_empty() {
        return walks;
    }
    without_named_by_makers(s, t, walks)
}

#[cold]
#[inline(never)]
fn without_named_by_makers<L: Layout>(s: &State<L>, t: &GameTable, walks: Keywords) -> Keywords {
    makers(s, t, RuleKind::LandwalkIgnored).fold(walks, |left, (maker, id, _)| {
        let Governed::BlockDespite(named) = t.rule(id).what else {
            unreachable!("a rule about blocking despite a landwalk");
        };
        left.minus(s.words_of(maker).landwalk(named))
    })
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
