//! The changes static abilities make to what unlocking a door costs
//! ([`vellum_card::Governed::UnlockCosts`]), as "Unlock costs you pay cost {1} less." says.
//!
//! Implements: none. Finds the cost changes that the total cost of a special action counts.

use vellum_card::{Governed, ManaCost, SpellCost};

use super::ability_cost::Reductions;
use super::rule_change::{maker_of, object_rules, own_condition_holds};
use crate::filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// What `player` pays to unlock a door whose printed unlock cost is `cost`: the increases that
/// static abilities make, then their reductions, both of generic mana only (see [CR 601.2f]:
/// "The total cost is the mana cost or alternative cost (as determined in rule 601.2b), plus
/// all additional costs and cost increases, and minus all cost reductions.", and
/// see [CR 118.7a]: "Effects that reduce a cost by an amount of generic mana affect only the
/// generic mana component of that cost."). The printed cost, and no search, in a game whose
/// cards make no such change. No printed unlock cost has a monocolored hybrid symbol, so none
/// is reduced by what it could be paid with.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
#[inline]
pub(crate) fn changed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
) -> ManaCost {
    let rules = t.rules_of(RuleKind::UnlockCost);
    if rules.is_empty() {
        return cost;
    }
    changed_in_force(s, t, player, cost, rules)
}

/// [`changed`] in a game whose cards make such a change. Each permanent whose static ability
/// makes one reads "you" for its own controller (see [CR 109.5]: "For a static ability, this
/// is the current controller of the object it's on."). A permanent that has lost that ability
/// makes none (see [CR 613.1f]), one whose condition fails makes none, and each of a stack of
/// identical tokens makes it once.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
#[cold]
#[inline(never)]
fn changed_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    rules: Rules,
) -> ManaCost {
    let lost = s.abilities_may_be_lost();
    let mut out = Reductions::NONE;
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::UnlockCosts(change) = rule.what else {
                unreachable!("a rule change about what unlocking a door costs");
            };
            if !filter::is_for(&rule.players, player, d.controller)
                || (lost && maker_of(s, t, maker, id).is_none())
                || !own_condition_holds(s, t, maker, id)
            {
                continue;
            }
            let makers = u32::try_from(s.multiplicity(maker)).unwrap_or(u32::MAX);
            let by = |n: u8| u32::from(n).saturating_mul(makers);
            if let SpellCost::More(n) = change {
                out.more = out.more.saturating_add(by(n));
            } else if let SpellCost::Less(n) = change {
                out.less = out.less.saturating_add(by(n));
            } else {
                unreachable!("the card table accepts a fixed change");
            }
        }
    }
    let less = u8::try_from(out.less).unwrap_or(u8::MAX);
    out.raised(cost).map_generic(|n| n.saturating_sub(less))
}
