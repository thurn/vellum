//! The cost parts that static abilities add to other permanents' activated abilities
//! ([`vellum_card::Governed::AbilityCostPart`]), as "Activated abilities of nontoken Rebels cost an
//! additional 'Sacrifice a land' to activate." says, and to the spells players cast
//! ([`vellum_card::SpellCost::PartPerSymbol`]).
//!
//! Implements: none. Finds the parts that `casting::added_part` pays (see CR 601.2f).

use vellum_card::{AbilitySources, Chosen, Face, Governed, Measure, SpellCost};

use super::rule_change::{maker_of, object_rules, own_condition_holds};
use crate::card::{Ability, AbilityKind};
use crate::casting::own_mana_cost;
use crate::filter::{self, Evaluate as _};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::{Capability, GameTable};

/// Whether some card of the game adds a part to the cost of activated abilities or of spells.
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
    {
        return parts;
    }
    let on_battlefield = s.object(source).on_battlefield();
    let lost = s.abilities_may_be_lost();
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::AbilityCostPart { cost, part } = rule.what else {
                // One that adds a part to spells.
                continue;
            };
            let from_source = if let AbilitySources::Matching(sources) = cost.sources {
                on_battlefield && sources.matches(s, t, source, d.controller, &s.words_of(maker))
            } else {
                // An ability of an object in any zone.
                debug_assert_eq!(cost.sources, AbilitySources::Any);
                true
            };
            if (ability.kind() == AbilityKind::Mana && !cost.mana_abilities)
                || !filter::is_for(&rule.players, player, d.controller)
                || !from_source
                || (lost && maker_of(s, t, maker, id).is_none())
                || !own_condition_holds(s, t, maker, id)
            {
                continue;
            }
            #[cfg(debug_assertions)]
            if let Some((_, ability)) = maker_of(s, t, maker, id) {
                crate::coverage::hit(ability);
            }
            let times = cost.per_symbol().map_or(1, |color| {
                let printed = own_mana_cost::of(s, t, player, Some(s.object_ref(source)), ability);
                printed.symbols_of(color)
            });
            add(&mut parts, s, maker, part, times);
        }
    }
    parts
}

/// Adds what the permanent in `maker`, each of a stack of tokens, asks for with `part`, `times` over.
fn add<L: Layout>(
    parts: &mut Vec<&'static Chosen>,
    s: &State<L>,
    maker: L::Slot,
    part: &'static vellum_card::CostPart,
    times: u64,
) {
    let (chosen, each) = paid_with(part);
    let count = s
        .multiplicity(maker)
        .saturating_mul(each)
        .saturating_mul(times);
    // No player has more permanents to sacrifice than this.
    let count = usize::from(u8::try_from(count).unwrap_or(u8::MAX));
    parts.extend(std::iter::repeat_n(chosen, count));
}

/// The permanents that `player` sacrifices beside the rest of the cost to cast a spell as `face`, one entry for each ([`SpellCost::PartPerSymbol`]). The symbols are those of the mana cost
/// of the face, which is the combined one of a fused spell and none of a face-down one, whether or
/// not that cost is paid. Call it only where [`possible`] says that a card adds something.
#[cold]
#[inline(never)]
pub(crate) fn added_to_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> Vec<&'static Chosen> {
    let rules = t.rules_of(RuleKind::AbilityCostPart);
    let mut parts = Vec::new();
    let lost = s.abilities_may_be_lost();
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Some((part, color)) = part_per_symbol(rule.what) else {
                continue;
            };
            let symbols = face.cost.symbols_of(color);
            if symbols == 0
                || !filter::is_for(&rule.players, player, d.controller)
                || (lost && maker_of(s, t, maker, id).is_none())
                || !own_condition_holds(s, t, maker, id)
            {
                continue;
            }
            #[cfg(debug_assertions)]
            if let Some((_, ability)) = maker_of(s, t, maker, id) {
                crate::coverage::hit(ability);
            }
            add(&mut parts, s, maker, part, symbols);
        }
    }
    parts
}

/// The part that `what` adds to a spell for each symbol of a color, or `None` for any other rule.
fn part_per_symbol(
    what: Governed,
) -> Option<(&'static vellum_card::CostPart, vellum_card::ManaColor)> {
    if let Governed::SpellCosts {
        change: SpellCost::PartPerSymbol(part, color),
        ..
    } = what
    {
        Some((part, color))
    } else {
        None
    }
}

/// The one part that the cards of the game add to the costs of spells and abilities, or `None`
/// when they add none or differ: what a question about an added cost asks for (see CR 601.2f:
/// "The total cost is the mana cost or alternative cost ..., plus all additional costs and cost
/// increases").
pub(crate) fn only_added(t: &GameTable) -> Option<&'static Chosen> {
    let mut added = (t.rules_of(RuleKind::AbilityCostPart).iter()).filter_map(|id| {
        let what = t.rule(id).what;
        let part = if let Governed::AbilityCostPart { part, .. } = what {
            Some(part)
        } else {
            part_per_symbol(what).map(|(part, _)| part)
        };
        part.map(|part| paid_with(part).0)
    });
    let first = added.next()?;
    added.all(|other| other == first).then_some(first)
}

/// [`of_any`] of the cards that add a part to spells.
pub(crate) fn of_any_spell(t: &GameTable) -> Option<&'static Chosen> {
    (t.rules_of(RuleKind::AbilityCostPart).iter())
        .find_map(|id| part_per_symbol(t.rule(id).what))
        .map(|(part, _)| paid_with(part).0)
}

/// What the first card of the game that adds a part asks for: what an activation still owes to a
/// permanent that has left since the total cost was locked in (see CR 601.2f).
pub(crate) fn of_any(t: &GameTable) -> Option<&'static Chosen> {
    t.rules_of(RuleKind::AbilityCostPart).iter().find_map(|id| {
        if let Governed::AbilityCostPart { part, .. } = t.rule(id).what {
            Some(paid_with(part).0)
        } else {
            None
        }
    })
}

/// The permanents that `part` takes, and how many of them.
fn paid_with(part: &'static vellum_card::CostPart) -> (&'static Chosen, u64) {
    match part.adds_to_abilities() {
        Some(
            chosen @ Chosen {
                measure: Measure::Count(n),
                ..
            },
        ) => (chosen, u64::from(*n)),
        _ => unreachable!("the vocabulary refuses any other part"),
    }
}
