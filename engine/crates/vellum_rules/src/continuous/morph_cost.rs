//! Static increases to morph and megamorph turn-face-up costs
//! ([`vellum_card::Governed::MorphCost`]), as "All morph costs cost {2} more." says.
//!
//! Implements: none. Finds the cost increases that turning a permanent face up counts.

use vellum_card::{Governed, ManaCost};

use super::rule_change::{maker_of, object_rules, own_condition_holds};
use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// What `player` pays to turn a permanent face up with a morph or megamorph cost whose printed
/// mana cost is `cost`, after static cost increases (see [CR 601.2f] and see [CR 702.37e]).
/// Returns `cost` unchanged, with no scan, when no card in the game changes morph costs.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 702.37e]: https://yawgatog.com/resources/magic-rules/#R70237e
#[inline]
pub(crate) fn increase<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
) -> ManaCost {
    let rules = t.rules_of(RuleKind::MorphCost);
    if rules.is_empty() {
        return cost;
    }
    increase_in_force(s, t, player, cost, rules)
}

/// [`increase`] in a game whose cards contain a [`RuleKind::MorphCost`] rule. Each permanent with
/// such a static ability reads "you" for its controller (see [CR 109.5]), contributes nothing if it
/// has lost that ability (see [CR 613.1f]) or its condition fails, and applies once per object in
/// a token stack.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
#[cold]
#[inline(never)]
fn increase_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    rules: Rules,
) -> ManaCost {
    let lost = s.abilities_may_be_lost();
    let mut out = cost;
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::MorphCost(extra) = rule.what else {
                unreachable!("a rule change about what morph costs");
            };
            if !filter::is_for(&rule.players, player, d.controller)
                || (lost && maker_of(s, t, maker, id).is_none())
                || !own_condition_holds(s, t, maker, id)
            {
                continue;
            }
            let count = usize::from(u8::try_from(s.multiplicity(maker)).unwrap_or(u8::MAX));
            for _ in 0..count {
                out = out.plus(extra);
            }
        }
    }
    out
}
