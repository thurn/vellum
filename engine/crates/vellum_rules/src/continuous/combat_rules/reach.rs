//! Creatures that can block some attackers "as though it had reach"
//! ([`vellum_card::Governed::ReachAgainst`]), read as blockers are declared (see [CR 509.1b]).
//! The blocker counts as having reach for that attacker and for nothing else. A game whose cards
//! say none asks one test of its table.
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//!
//! Implements: none. Reads the permission for the declaration of blockers.

use vellum_card::{Filter, Governed};

use super::any_rule_in_force;
use crate::card::Keywords;
use crate::filter::Evaluate;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether `blocker` can block `attacker` as though it had reach: it, an Aura or Equipment
/// attached to it, or another permanent says so of attackers with a quality that `attacker` has
/// now.
#[inline]
pub(crate) fn reaches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::ReachAgainst);
    !of_kind.is_empty() && reaches_in_force(s, t, blocker, attacker, of_kind)
}

#[cold]
#[inline(never)]
fn reaches_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
    of_kind: Rules,
) -> bool {
    any_rule_in_force(s, t, blocker, of_kind, &mut |id, (_, you), words| {
        let Governed::ReachAgainst(_, attackers) = t.rule(id).what else {
            unreachable!("a rule of kind `ReachAgainst`");
        };
        attackers.matches(s, t, attacker, you, words)
    })
}

/// Whether `filter` accepts a creature for having reach, whatever else it is, as that of "can't be
/// blocked except by creatures with flying or reach" does.
pub(super) fn accepts_reach(filter: &Filter) -> bool {
    if let Filter::AnyOf(filters) = filter {
        filters.iter().any(accepts_reach)
    } else {
        *filter == Filter::Keywords(Keywords::REACH)
    }
}
