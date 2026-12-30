//! The cost parts that static abilities add to other permanents' activated abilities
//! ([`vellum_card::Governed::AbilityCostPart`]), as "Activated abilities of nontoken Rebels cost an
//! additional 'Sacrifice a land' to activate." says.
//!
//! Implements: none. Finds the parts that `casting::added_part` pays (see CR 601.2f).

use vellum_card::{AbilitySources, Chosen, Governed, Measure};

use super::rule_change::{maker_of, object_rules, own_condition_holds};
use crate::card::{Ability, AbilityKind};
use crate::filter::{self, Evaluate as _};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::{Capability, GameTable};

/// Whether some card of the game adds a part to the cost of activated abilities.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::AbilityCostPart).is_empty()
}

/// The permanents that `player` sacrifices beside the rest of the cost to activate `ability` of the
/// object in `source`, one entry for each: which may pay it. Each permanent that says so adds its
/// own, and each of a stack of tokens. Empty for a special action, which is no activated ability (see
/// CR 116.2), and in a game whose cards add nothing.
#[inline]
pub(crate) fn added<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> Vec<&'static Chosen> {
    let rules = t.rules_of(RuleKind::AbilityCostPart);
    if rules.is_empty() {
        return Vec::new();
    }
    added_in_force(s, t, player, source, ability, rules)
}

/// [`added`] is not empty: a mana ability that asks for a sacrifice is activated at priority alone, as
/// one whose cost is raised is ([`super::ability_cost::is_raised`]), and no payment plans it.
#[inline]
pub(crate) fn adds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
) -> bool {
    t.can(Capability::ActivationTax) && !added(s, t, player, source, ability).is_empty()
}

#[cold]
#[inline(never)]
fn added_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    ability: &Ability,
    rules: Rules,
) -> Vec<&'static Chosen> {
    let mut parts = Vec::new();
    if !matches!(ability.kind(), AbilityKind::Activated | AbilityKind::Mana)
        || ability.is_special_action()
        || !s.object(source).on_battlefield()
    {
        return parts;
    }
    let lost = s.abilities_may_be_lost();
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::AbilityCostPart { cost, part } = rule.what else {
                unreachable!("a rule change that adds a part to a cost");
            };
            let AbilitySources::Matching(sources) = cost.sources else {
                unreachable!("the vocabulary refuses any other sources");
            };
            if (ability.kind() == AbilityKind::Mana && !cost.mana_abilities)
                || !filter::is_for(&rule.players, player, d.controller)
                || !sources.matches(s, t, source, d.controller, &s.words_of(maker))
                || (lost && maker_of(s, t, maker, id).is_none())
                || !own_condition_holds(s, t, maker, id)
            {
                continue;
            }
            #[cfg(debug_assertions)]
            if let Some((_, ability)) = maker_of(s, t, maker, id) {
                crate::coverage::hit(ability);
            }
            let (chosen, each) = paid_with(part);
            let makers = usize::try_from(s.multiplicity(maker)).unwrap_or(usize::MAX);
            // No player has more permanents to sacrifice than this.
            let count = makers.saturating_mul(each).min(usize::from(u8::MAX));
            parts.extend(std::iter::repeat_n(chosen, count));
        }
    }
    parts
}

/// What the first card of the game that adds a part asks for: what an activation still owes to a
/// permanent that has left since the total cost was locked in (see CR 601.2f).
pub(crate) fn of_any(t: &GameTable) -> Option<&'static Chosen> {
    let id = t.rules_of(RuleKind::AbilityCostPart).iter().next()?;
    if let Governed::AbilityCostPart { part, .. } = t.rule(id).what {
        Some(paid_with(part).0)
    } else {
        None
    }
}

/// The permanents that `part` takes, and how many of them.
fn paid_with(part: &'static vellum_card::CostPart) -> (&'static Chosen, usize) {
    match part.adds_to_abilities() {
        Some(
            chosen @ Chosen {
                measure: Measure::Count(n),
                ..
            },
        ) => (chosen, usize::from(*n)),
        _ => unreachable!("the vocabulary refuses any other part"),
    }
}
